import assert from 'node:assert/strict'
import test from 'node:test'
import { day } from '../src/feed.ts'
import { limit } from '../src/learning-data.ts'
import { Activity, arms, firstIssue, initial, mask, replay } from '../src/learning.ts'
import { Cells } from '../src/outlook.ts'

// A recent source favors cell 0 along a sheet, while the radial kernel
// puts most of its mass in cell 1. The older source sets the activity scale.
const cells = new Cells(4)
const seeds = {
  stable: Float32Array.from({ length: cells.n }, (_, i) => (i === 0 ? 0.24 : 0.04)),
  muted: Float32Array.from({ length: cells.n }, (_, i) => (i === 1 ? 0.24 : 0.04)),
}
const kernel = (lat, lon) => {
  const cell = cells.index(lat, lon)
  return [
    { cell, radial: 0.4, geometry: 0.9 },
    { cell: (cell + 1) % cells.n, radial: 0.6, geometry: 0.1 },
  ]
}
const at = (days) => firstIssue + days * day
const event = (id, days, i, mag = 4.8) => ({
  id,
  time: at(days),
  lat: cells.lat[i],
  lon: cells.lon[i],
  mag,
})
const history = [event('old', -500, 2, 8), event('recent', -1, 0)]
const run = (observations, end, score) => replay(cells, seeds, kernel, history, observations, at(end), score)
const close = (x, y, tol = 1e-12) => assert.ok(Math.abs(x - y) <= tol, x + ' vs ' + y)

function sameIssue(left, right) {
  for (const arm of arms) {
    assert.deepEqual(left.issue[arm].shares, right.issue[arm].shares)
    assert.deepEqual(left.issue[arm].map(), right.issue[arm].map())
  }
}

test('each UTC day has one forecast before any of its events, including tied reports at midnight', () => {
  const rows = [event('z', 0, 0), event('a', 0, 1), event('b', 0.75, 2), event('c', 1, 4)]
  const scored = []
  const full = run(rows, 3, (f) => scored.push(f))
  const reversed = run(rows.toReversed(), 3)
  assert.deepEqual(full.states, reversed.states)
  assert.deepEqual(
    scored.map((f) => f.time),
    [at(0), at(1)],
  )
  assert.deepEqual(
    scored[0].events.map((e) => e.id),
    ['a', 'z', 'b'],
  )
  assert.deepEqual(
    scored.map((f) => f.cells),
    [[1, 0, 2], [4]],
  )
  for (const f of scored) {
    const prefix = replay(
      cells,
      seeds,
      kernel,
      history,
      rows.filter((e) => e.time < f.time),
      f.time,
    )
    sameIssue(f, prefix.frame(f.time))
    sameIssue(f, full.frame(f.time))
    sameIssue(f, reversed.frame(f.time))
    for (const arm of arms) assert.deepEqual(full.states.get(f.time + day)[arm], f.issue[arm].update(f.cells))
  }
  assert.deepEqual(full.frame(at(2)).events, [])
  assert.deepEqual(full.states.get(at(2)), full.states.get(at(3)))
  assert.throws(() => full.frame(at(4)))
})

test('geometry votes move in opposite directions on a hit and a miss, with matched controls', () => {
  const issue = run([], 0).frame(firstIssue).issue
  const selected = mask(issue.learning.map())
  assert.equal(selected[0], 1)
  assert.equal(selected[1], 0)
  assert.deepEqual(issue.constant.map(), issue.learning.map())
  for (const i of [0, 1]) {
    const fit = run([event('feedback', 0.5, i)], 1)
    const next = fit.states.get(at(1))
    const votes = fit.frame(at(1)).issue
    for (const j of [2, 3]) assert.equal(Math.sign(next.learning.beta[j]), i === 0 ? 1 : -1)
    assert.deepEqual(next.constant, initial())
    assert.equal(votes.constant.shares.stable, 0.5)
    assert.equal(votes.constant.shares.shape, 0.5)
    assert.equal(next.radial.beta[3], 0)
    assert.equal(votes.radial.shares.shape, 0)
    assert.notEqual(next.radial.beta[2], 0)
    assert.deepEqual(next.muted.beta.slice(2), [0, 0])
    assert.equal(votes.muted.shares.stable, 0)
    assert.equal(votes.muted.shares.shape, 0)
    for (const arm of ['learning', 'radial', 'muted']) assert.notEqual(next[arm].beta[0], 0)
    assert.notDeepEqual(votes.learning.map(), votes.constant.map())
  }
})

test('catalog revisions replace the affected suffix and preserve forecasts through the revised day', () => {
  const before = event('first', 0.25, 0)
  const old = event('changed', 1.25, 1)
  const revised = event('changed', 1.25, 3, 6)
  const after = event('last', 2.5, 4)
  const original = run([before, old, after], 3)
  const corrected = run([before, revised, after], 3)
  sameIssue(original.frame(at(1)), corrected.frame(at(1)))
  assert.notDeepEqual(original.frame(at(2)).issue.learning.map(), corrected.frame(at(2)).issue.learning.map())
  sameIssue(corrected.frame(at(2)), run([before, revised], 2).frame(at(2)))
  sameIssue(corrected.frame(at(3)), run(corrected.events, 3).frame(at(3)))
  sameIssue(original.frame(at(3)), run(original.events, 3).frame(at(3)))
})

test('quiet days decay activity without learning, then return to the normalized prior', () => {
  const result = run([], 181)
  const t0 = result.frame(at(0)).issue.learning.shares
  const t1 = result.frame(at(1)).issue.learning.shares
  close(t1.fast / t1.slow / (t0.fast / t0.slow), 2 ** (-1 / 2 + 1 / 30))
  for (const arm of arms) {
    assert.deepEqual(result.states.get(at(181))[arm], initial())
    for (const t of [0, 1, 179, 180, 181]) {
      const issue = result.frame(at(t)).issue[arm]
      const p = issue.map()
      assert.ok(p.every((v, i) => v > 0 && v === issue.probability(i)))
      close(
        p.reduce((s, x) => s + x, 0),
        1,
      )
      assert.equal(issue.shares.fast > 0, t < 180)
      assert.equal(issue.shares.slow > 0, t < 180)
    }
  }
  close(result.frame(at(181)).issue.learning.probability(0), 0.14, 1e-7)
})

test('all four gradients match finite differences of the normalized event log score', () => {
  const fields = new Activity(cells, seeds, history, kernel).fields(firstIssue)
  const state = { beta: [0.35, -0.6, 0.7, -0.2], squares: [4, 6, 8, 10] }
  const ids = [0, 0, 1, 3, 4]
  const next = fields('learning', state).update(ids)
  for (const [j, b] of state.beta.entries()) {
    const score = (delta) => {
      const issue = fields('learning', { ...state, beta: state.beta.with(j, b + delta) })
      return ids.reduce((s, i) => s + Math.log(issue.probability(i)), 0)
    }
    const h = 1e-5
    const gradient = (score(h) - score(-h)) / (2 * h)
    close(next.squares[j], state.squares[j] + gradient ** 2, 1e-8)
    close(next.beta[j], b * (1 - 1 / 365) + (0.25 * gradient) / Math.sqrt(next.squares[j]), 1e-9)
  }
})

test('large daily clusters have bounded influence while all reports are scored', () => {
  const cluster = (n) =>
    run(
      Array.from({ length: n }, (_, i) => event('repeat' + i, 0.5, 0)),
      1,
    )
  const short = cluster(12)
  const long = cluster(60)
  assert.equal(long.frame(firstIssue).cells.length, 60)
  for (const arm of arms) {
    const a = short.states.get(at(1))[arm],
      b = long.states.get(at(1))[arm]
    for (const [j, v] of a.beta.entries()) {
      close(v, b.beta[j])
      close(a.squares[j], b.squares[j])
    }
    // The cap limits the parameter update, not actual activity the next day.
    assert.ok(long.frame(at(1)).issue[arm].shares.fast > short.frame(at(1)).issue[arm].shares.fast)
  }
})

test('rejects incomplete days, invalid seeds, duplicate observations and reserved dates', () => {
  const row = event('target', 0, 2)
  assert.throws(() => run([row], 0))
  assert.throws(() => run([row], 0.5))
  assert.throws(() => run([row, row], 1))
  assert.throws(() => run([{ ...row, id: 'old' }], 1))
  assert.throws(() => run(history, 1))
  assert.throws(() => replay(cells, seeds, kernel, [row], [], firstIssue))
  assert.throws(() => replay(cells, seeds, kernel, history, [], limit + day))
  assert.throws(() => replay(cells, seeds, kernel, history, [{ ...row, time: limit }], limit))
  for (const bad of [
    { lat: NaN },
    { lat: null },
    { lon: '50' },
    { lon: 181 },
    { id: '' },
    { id: 1 },
    { mag: 4.7 },
  ]) {
    assert.throws(() => run([{ ...row, ...bad }], 1))
  }
  for (const stable of [Float32Array.of(1), seeds.stable.with(0, 0), seeds.stable.with(0, 0.5)]) {
    assert.throws(() => new Activity(cells, { ...seeds, stable }, history, kernel))
  }
})

test('the top 5% agrees with full sorting, including ties, without changing probability order', () => {
  for (const n of [1, 2, 19, 20, 21, 40, 41, 137]) {
    for (const f of [() => 1, (i) => i + 1, (i) => n - i, (i) => 1 + ((i * 7) % 9)]) {
      const p = Float64Array.from({ length: n }, (_, i) => f(i))
      const original = p.slice()
      const ids = [...p.keys()].sort((a, b) => p[b] - p[a] || a - b).slice(0, Math.ceil(0.05 * n))
      assert.deepEqual(
        mask(p),
        Uint8Array.from(p, (_, i) => Number(ids.includes(i))),
      )
      assert.deepEqual(p, original)
    }
  }
})
