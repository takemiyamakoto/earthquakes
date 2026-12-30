import assert from 'node:assert/strict'
import test from 'node:test'
import { xyz } from '../src/catalog.ts'
import { evolvingReplay, movement, updatedFit } from '../src/deform.ts'
import { day } from '../src/feed.ts'
import { firstIssue } from '../src/learning.ts'
import { Cells } from '../src/outlook.ts'
import { height, surface } from '../src/patches.ts'

// Two vertical sheets, one bisecting the cells on either side of the date line.
// Local axes point north, up and east. Positive displacement crosses to −179°.
const cells = new Cells(119)
const east = cells.index(0, -179.9)
const west = cells.index(0, 179.9)
const sheet = (lon) => ({
  origin: [0, lon, 150],
  axes: [xyz(90, lon), xyz(0, lon), xyz(0, lon + 90)],
  coef: [0, 0, 0, 0, 0, 0],
  spread: [120, 35],
  sigma: 32,
  weight: 0.5,
  n: 100,
})
const fit = { fit: { years: [1973, 2023], events: 200 }, patches: [sheet(180), sheet(0)] }
const uniform = () => new Float32Array(cells.n).fill(1 / cells.n)
const seeds = { stable: uniform(), muted: uniform() }
const at = (t) => firstIssue + t * day
const event = (t, i) => ({ id: String(t), time: at(t), lat: cells.lat[i], lon: cells.lon[i], mag: 4.8 })
const history = [{ ...event(-500, west), mag: 8.5 }]
const run = (rows, end, score) => evolvingReplay(cells, seeds, fit, history, rows, at(end), score)
const points = [[-Math.sqrt(3), 1], [0, 4], [Math.sqrt(3), 1]]

test('a completed week moves the sheet toward the observed side across the antimeridian', () => {
  const original = structuredClone(fit)
  for (const [target, other] of [[east, west], [west, east]]) {
    const trial = run([event(0, target)], 7)
    const state = trial.geometry(at(7))
    const local = updatedFit(fit, state, false)
    const flex = updatedFit(fit, state)
    const { flex: moved, local: fixed } = trial.frame(at(7)).issue
    assert.equal(state.theta.length, 12)
    assert.deepEqual(local.patches.map((p) => p.weight), flex.patches.map((p) => p.weight))
    assert.deepEqual(local.patches[0].coef, original.patches[0].coef)
    assert.ok(local.patches[0].weight > local.patches[1].weight)
    assert.ok(Math.abs(flex.patches[0].weight + flex.patches[1].weight - 1) < 1e-12)
    const [lat, lon] = surface(flex.patches[0], 0, 0)
    assert.equal(cells.index(lat, lon), target)
    assert.ok(moved.probability(target) > fixed.probability(target))
    assert.ok(moved.probability(other) < fixed.probability(other))
  }
  assert.deepEqual(fit, original)
})

test('weekly geometry and daily scores use only earlier events, even on an update boundary', () => {
  const rows = [event(0.5, east), event(6.75, east), event(7, west), event(13.5, west)]
  const scored = []
  const trial = run(rows.toReversed(), 14, (frame) => scored.push(frame))
  assert.deepEqual(trial.geometry(at(6)), trial.geometry(firstIssue))
  assert.notDeepEqual(trial.geometry(at(7)), trial.geometry(at(6)))
  assert.deepEqual(trial.geometry(at(13)), trial.geometry(at(7)))
  assert.notDeepEqual(trial.geometry(at(14)), trial.geometry(at(7)))
  assert.deepEqual(scored.map((f) => f.time), [0, 6, 7, 13].map(at))
  for (const { time, issue } of scored) {
    const prefix = run(rows.filter((e) => e.time < time), (time - firstIssue) / day)
    assert.deepEqual(trial.geometry(time), prefix.geometry(time))
    const before = prefix.frame(time).issue
    const replayed = trial.frame(time).issue
    for (const key of ['learning', 'local', 'flex']) {
      const map = issue[key].map()
      assert.deepEqual(map, before[key].map())
      assert.deepEqual(map, replayed[key].map())
      assert.ok(map.every((p, i) => p > 0 && p === issue[key].probability(i)))
      assert.ok(Math.abs(map.reduce((sum, p) => sum + p, 0) - 1) < 1e-10)
    }
  }
})

test('empty weeks preserve the initial geometry and incomplete issues are rejected', () => {
  const trial = run([], 14)
  assert.deepEqual(trial.geometry(at(14)), trial.geometry(firstIssue))
  assert.ok(trial.geometry(at(14)).theta.every((x) => x === 0))
  const { local, flex } = trial.frame(at(14)).issue
  assert.deepEqual(local.map(), flex.map())
  assert.throws(() => trial.geometry(at(15)))
  assert.throws(() => trial.frame(at(6.5)))
  assert.throws(() => run([event(7, west)], 7))
})

test('repeated clusters reach the per-sheet displacement cap without changing the remote shape', () => {
  const prior = new Float32Array(cells.n).fill(0.2 / cells.n)
  for (const i of [east, west, cells.index(0, -0.1), cells.index(0, 0.1)]) prior[i] += 0.2
  const past = Array.from({ length: 100 }, (_, i) => ({ ...event(-500 - i, west), mag: 8.5 }))
  const rows = Array.from({ length: 60 }, (_, i) => event(7 * Math.floor(i / 12) + (i % 12) / 16, east))
  const trial = evolvingReplay(cells, { stable: prior, muted: prior }, fit, past, rows, at(35))
  const { rates, theta } = trial.geometry(at(35))
  assert.ok(rates.every((r) => Math.abs(r) <= 1.2))
  assert.ok(Math.abs(movement(fit.patches[0], theta, 0) - 15) < 1e-12)
  assert.equal(movement(fit.patches[1], theta, 1), 0)
})

test('reported RMS movement agrees with the rendered quadratic in kilometres', () => {
  const theta = Float64Array.of(0, 0, 0, 0, 0, 0, 0.1, -0.2, 0.3, 0.2, 0.1, -0.1)
  const p = updatedFit(fit, { rates: Float64Array.of(0, 0), theta }).patches[1]
  // Three-point Gaussian quadrature integrates squared quadratic height exactly.
  let square = 0
  for (const [x, a] of points)
    for (const [y, b] of points) square += (a * b * height(p, x * p.spread[0], y * p.spread[1]) ** 2) / 36
  assert.ok(Math.abs(Math.sqrt(square) - movement(fit.patches[1], theta, 1)) < 1e-12)
})

test('all six first-week updates match central differences of a full nonlinear projection', () => {
  const patch = {
    ...sheet(180),
    weight: 1,
    axes: [[0, 0, 1], [-0.8, -0.6, 0], [0.6, -0.8, 0]],
    coef: [2, 0.12, -0.1, 0.0007, -0.002, 0.002],
  }
  const model = { fit: { ...fit.fit, events: 100 }, patches: [patch] }
  const target = cells.index(1.5, -179.9)
  const trial = evolvingReplay(cells, seeds, model, history, [event(0, target)], at(7))
  const { theta } = trial.geometry(at(7))

  // Reproject each perturbed surface independently, checking that no node
  // crosses a depth or distance cutoff during the finite difference.
  const bw = 0.48 * cells.km
  const project = (p) => {
    const mass = new Float64Array(cells.n)
    const support = []
    for (const [x, a] of points)
      for (const [y, b] of points)
        for (const [z, c] of points) {
          const coef = p.coef.with(0, p.coef[0] + z * p.sigma)
          const [lat, lon, depth] = surface({ ...p, coef }, x * p.spread[0], y * p.spread[1])
          assert.ok(depth > 0 && depth < 700)
          const weights = new Map()
          cells.near(lat, lon, 3.5 * bw, (i, _e, _n, r) => weights.set(i, Math.exp(-0.5 * (r / bw) ** 2)))
          support.push([...weights.keys()])
          const sum = [...weights.values()].reduce((s, w) => s + w, 0)
          for (const [i, w] of weights) mass[i] += (a * b * c * w) / (216 * sum)
        }
    return { mass, support }
  }
  // Hold the initial background allocation fixed and redistribute only its
  // patch mass, using the exact ratio of moved to original density.
  const initial = project(patch)
  const prior = 1 / cells.n
  const allocate = (mass) => mass.map((v, i) => (0.85 * prior * v) / (initial.mass[i] + prior))
  const total = (mass) => mass.reduce((s, v) => s + v, 0)
  const base = allocate(initial.mass)
  const score = (k, delta) => {
    const step = { rates: Float64Array.of(0), theta: new Float64Array(6).with(k, delta) }
    const moved = project(updatedFit(model, step).patches[0])
    assert.deepEqual(moved.support, initial.support)
    const tilted = allocate(moved.mass)
    return Math.log(prior - base[target] + (tilted[target] * total(base)) / total(tilted))
  }
  const h = 1e-4
  const gradient = theta.map((_, k) => (score(k, h) - score(k, -h)) / (2 * h))
  const scale = 0.25 / Math.hypot(0.5, ...gradient)
  for (const [k, g] of gradient.entries()) {
    assert.ok(Math.abs(g) > 1e-6)
    assert.ok(Math.abs(theta[k] - scale * g) < 1e-8, 'coefficient ' + k)
  }
})
