import test from 'node:test'
import assert from 'node:assert/strict'
import { day } from '../src/feed.ts'
import { firstIssue } from '../src/learning.ts'
import { limit } from '../src/learning-data.ts'
import { Cells } from '../src/outlook.ts'
import { responseReplays, prepare, forecast, quiet } from '../src/response.ts'
import { initial, pass } from '../scripts/train-response.mjs'

const cells = new Cells(119)
const base = new Float64Array(cells.n).fill(1 / cells.n)
const patch = {
  origin: [0, 180, 150],
  axes: [
    [0, 0, 1],
    [-1, 0, 0],
    [0, -1, 0],
  ],
  spread: [120, 35],
  sigma: 24,
  weight: 1,
  coef: [2, 0.12, -0.1, 0.0007, -0.002, 0.002],
  n: 65,
}
const fit = { fit: { years: [1973, 2023], events: 65 }, patches: [patch] }
const at = (d) => firstIssue + day * d
const event = (d, lon, id = String(d)) => ({ time: at(d), id, lat: 1.2, lon, mag: 5.4 })
const history = [event(-0.5, 179.91)]
const rows = [event(0.1, -179.75), event(0.4, -179.95), event(1, 179.9), event(3, 179.8)]
const response = initial()
response.shape[0] = 0.7
const model = { through: 2023, models: { response, plain: initial(), isotropic: initial() } }
const trial = (events, end) => responseReplays(cells, base, fit, history, events, at(end), model)
test('daily geometry and cell probabilities reproduce every prefix including simultaneous and revised reports', () => {
  const all = trial(rows.toReversed(), 4)('response')
  for (let t = 0; t <= 4; t++) {
    const expected = trial(
      rows.filter((e) => e.time < at(t)),
      t,
    )('response')
    const p = all.map(at(t))
    assert.deepEqual(expected.map(at(t)), p)
    assert.deepEqual(expected.detail(at(t)), all.detail(at(t)))
    assert.ok(p.every((x) => x > 0) && Math.abs(p.reduce((a, b) => a + b, 0) - 1) < 1e-10)
  }
  const corrected = trial([event(0.1, 23), ...rows.slice(1)], 4)('response')
  assert.deepEqual(corrected.map(at(0)), all.map(at(0)))
  assert.notDeepEqual(corrected.map(at(1)), all.map(at(1)))
  const tied = prepare(cells, base, fit, [], [event(0, 180, 'b'), event(0, -180, 'a')], at(0), at(2))
  assert.ok(tied.sources.every((s) => s.x[2] === 0 && s.x[3] === 0))
})
test('only a trained shape step bends the response, after 90 days the source expires', () => {
  const run = trial([], 91)
  const flex = run('response')
  assert.deepEqual(run('frozen').map(at(0)), run('plain').map(at(0)))
  assert.notDeepEqual(flex.map(at(0)), run('plain').map(at(0)))
  assert(
    flex
      .detail(at(0))
      .geometry.theta.slice(3)
      .some((x) => x !== 0),
  )
  assert(
    run('plain')
      .detail(at(0))
      .geometry.theta.every((x) => x === 0),
  )
  assert.equal(flex.detail(at(89)).active, 1)
  assert.equal(flex.detail(at(90)).active, 0)
  assert.equal(flex.detail(at(90)).source, null)
  assert.equal(flex.detail(at(90)).background, 1)
  assert.throws(() => flex.map(at(92)))
  assert.throws(() => trial(rows, 3))
  assert.throws(() => trial([history[0]], 1))
  assert.throws(() => trial([rows[0], rows[0]], 1))
  assert.throws(() => responseReplays(cells, base, fit, history, [], limit + day, model))
  assert.throws(() => responseReplays(cells, base, fit, history, [], at(1), { ...model, through: 2024 }))
})
// An independent antiderivative of the localized Poisson slope, including
// the cost of activation in cells that received zero events.
test('the daily objective differentiates through spatial normalization and both time scales', () => {
  const data = prepare(cells, base, fit, history, rows, at(0), at(4))
  const { f } = pass(data, response, 'response', 0, 1)
  const c = data.background[0]
  function value(b) {
    const model = forecast(data, b, 'response')
    let sum = 0
    for (let t = 0; t < 4; t++) {
      const { p, background } = model.run(at(t))
      const z = quiet / background
      const counts = new Uint32Array(p.length)
      for (const i of data.days[t].observed) counts[i]++
      for (let i = 0; i < p.length; i++) {
        const y = counts[i],
          r = z * p[i],
          a = c / (r + c)
        sum += y * Math.log(p[i]) + 0.15 * (y * Math.log(r) - r)
        sum += 40 * (y * (-0.5 * a * a + a ** 3 / 3) + c * (a - a * a + a ** 3 / 3))
      }
    }
    return sum
  }
  const derivatives = { fast: 0, slow: 0, shape: 0, spatial: 0 }
  for (const [j, s] of data.sources.entries()) {
    const v = f[j]
    derivatives.fast += v.a
    derivatives.slow += v.b
    for (let k = 0; k < v.k.length; k++) {
      const g = v.g[k] - v.k[k] * (v.a + v.b)
      derivatives.shape += g * (1 - v.strength ** 2) * s.bend[k]
      derivatives.spatial += g * s.spatial[12 * k]
    }
  }
  for (const [key, expected] of Object.entries(derivatives)) {
    const probe = (h) => {
      const b = structuredClone(response)
      b[key][key === 'spatial' ? 1 : 0] += h
      return value(b)
    }
    const numerical = (probe(0.0001) - probe(-0.0001)) / 0.0002
    assert.ok(Math.abs(numerical - expected) < 2e-6, key + ' ' + expected + ' vs ' + numerical)
  }
})
