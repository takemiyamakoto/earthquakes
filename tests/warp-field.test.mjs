import assert from 'node:assert/strict'
import { test } from 'node:test'
import { contrast } from '../src/clean-geometry.ts'
import { day } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'
import { move, stationary, warpField, width } from '../src/warp-field.ts'
import { columnsOf, cutoff, maps, validate, windowWeight } from '../src/warp-maps.ts'

const start = Date.UTC(2016, 0, 1)
const cells = new Cells(96)
const { n } = cells
const east = cells.index(0, 179.9),
  west = cells.index(0, -179.9),
  far = cells.index(0, 0)
const fit = {
  fit: { years: [1992, 2015] },
  patches: [
    {
      origin: [0, 180, 28],
      axes: [
        [0, -1, 0],
        [0, 0, 1],
        [1, 0, 0],
      ],
      coef: [1, 0.2, -0.1, 0.001, 0.0004, 0],
      spread: [60, 40],
      sigma: 6,
      weight: 1,
      n: 2,
    },
  ],
}
const prior = () => ({
  history: new Float32Array(12 * n),
  reporting: new Float32Array(10 * n),
  quality: new Float32Array(12 * n),
  errors: new Float32Array(4 * n),
})
const report = (t, mag = 4.8, lon = 179.9) => ({ time: start + t, mag, lon, lat: 0 })
const issue = (rows = [], data = prior()) => warpField(cells, fit, rows, start, data)
const close = (a, b) => assert(Math.abs(a - b) < 1e-11, a + ' vs ' + b)
const total = (p) => p.reduce((s, v) => s + v, 0)
const nonzero = (v) => v.some((x) => Math.abs(x) > 1e-10)
const zero = () => Array(width).fill(0)
const rule = { weights: zero().with(0, 1).with(8, 1), tail: 0, emphasis: 1 }

test('each seven-day update uses only the preceding 91 days, including the older boundary', () => {
  const old = report(-91 * day),
    last = report(-1, 4.1, -179.9),
    today = report(0)
  const rows = [
    report(-91 * day - 1),
    old,
    report(-2, 3.99),
    last,
    today,
    report(day),
    report(7 * day, 4.1),
    report(14 * day, 5.1, -179.9),
    report(15 * day, 5.3),
  ]
  const frame = issue(rows)
  const first = frame(start)
  assert.deepEqual(first, issue([old, last])(start))
  assert.notDeepEqual(first, issue([last])(start))
  assert.equal(frame(start + day), first)
  assert.equal(frame(start + 6 * day), first)
  const next = frame(start + 7 * day)
  assert.equal(next.since, start + 7 * day)
  // The two large reports occupy the same weekly bin. A report right at
  // the update must wait until the next week, even when replayed later.
  assert.deepEqual(next, issue([last, today])(next.since))
  assert.notDeepEqual(next.modes.slice(stationary), first.modes.slice(stationary))
  assert.deepEqual(next.modes.slice(0, stationary), first.modes.slice(0, stationary))
  assert.deepEqual(frame(start), first)
  assert.deepEqual(
    frame(start + 14 * day),
    issue(rows.filter((e) => e.time < start + 14 * day))(start + 14 * day),
  )
  for (const t of [start - day, start - 1, start + 1, NaN, Infinity])
    assert.throws(() => frame(t), RangeError)
})

test('both forecast-error priors can move a fitted patch across the antimeridian', () => {
  const data = prior()
  assert.equal(stationary, 8)
  assert.equal(width, 12)
  assert.notEqual(east, west)
  const neutral = issue()(start).modes
  assert(neutral.every((m) => !nonzero(m.theta)))
  // Opposite signed observed/expected discrepancies at the same epicenter.
  data.errors.set([11, 5, 1, 3], 4 * east)
  const modes = issue([], data)(start).modes
  const error = new Float64Array(n)
  error[east] = Math.log(12 / 6)
  const expected = contrast(cells, fit).direction(error)
  for (let k = 0; k < 6; k++) {
    close(modes[0].theta[k], expected.theta[k])
    close(modes[1].theta[k], -expected.theta[k])
  }
  assert(modes[0].projection[east] > 0 && modes[0].projection[west] > 0)
  assert(modes[1].projection[east] < 0 && modes[1].projection[west] < 0)
  assert.equal(modes[0].projection[far], 0)
  assert.deepEqual(modes.slice(2), neutral.slice(2))
  data.errors.set([100, 1, 0, 0], 4 * east)
  error[east] = 3
  assert.deepEqual(issue([], data)(start).modes[0].theta, contrast(cells, fit).direction(error).theta)
})

test('weekly offsets separate corroboration from a single magnitude band while preserving slopes and curvature', () => {
  const large = report(-1),
    small = report(-1, 4.79)
  const lone = issue([large])(start).modes
  const both = issue([large, small])(start).modes
  // Identical occupancy and priors in both bands give identical proposals.
  // With one band absent the mean proposal has half the amplitude.
  const [other, agree, tilt, bend] = both.slice(stationary).map((m) => m.theta)
  assert(!nonzero(other) && nonzero(agree) && nonzero(tilt) && nonzero(bend))
  assert(!nonzero(lone[9].theta))
  assert(nonzero(lone[8].theta))
  for (let j = 0; j < 6; j++) {
    const k = j === 0 ? 9 : j < 3 ? 10 : 11
    for (let m = 8; m < width; m++) if (m !== k) close(both[m].theta[j], 0)
    close(both[k].theta[j], 2 * lone[j === 0 ? 8 : k].theta[j])
  }
  assert.deepEqual(issue([report(-1, 4.8, -180.1)])(start).modes, lone)
})

test('projecting the displayed motion recovers both the full and historical-only map after tapering', () => {
  const data = prior()
  data.errors.set([5, 2, 1, 2], 4 * east)
  data.reporting.set([4, 2], 10 * west + 8)
  data.history.set([1, 2, 0, 1, 0.5, 0.25, 0, 0, 0.15, 0.1], 12 * east)
  data.quality[12 * east + 4] = 0.5
  const { modes } = issue([report(-1), report(-1, 4.1, -179.9)], data)(start)
  assert(modes.slice(0, stationary).every((m) => nonzero(m.theta)))
  const lens = contrast(cells, fit)
  const q = new Float64Array(n).fill(1)
  q[0] = 0
  q[west] = Math.exp(-1.45)
  const sum = total(q)
  for (let i = 0; i < n; i++) q[i] /= sum
  const before = q.slice(),
    weights = zero().map((_, k) => (k + 1) / 60)
  const { full, historical } = maps(q, columnsOf(modes), { ...rule, weights, tail: 0.25 })
  assert.deepEqual(q, before)
  assert.deepEqual(move(modes, zero()).theta, new Float64Array(6))
  assert.notDeepEqual(full, historical)
  for (const p of [full, historical]) {
    const keep = weights.map((v, k) => (p === full || k < stationary ? v : 0))
    const shape = move(modes, keep)
    assert.deepEqual(shape.rates, new Float64Array(fit.patches.length))
    const projected = lens.project(shape.theta).projected
    close(total(p), 1)
    assert.equal(p[0], 0)
    // Ratios against a distant, unmodified cell cancel the normalizer.
    const norm = Math.log(p[far] / q[far])
    for (let i = 1; i < n; i++) {
      const change = projected[3 * i] + projected[3 * i + 1] + projected[3 * i + 2]
      const tapered = change * (i === west ? 0.625 : 1)
      close(Math.log(p[i] / q[i]) - norm, Math.max(-0.65, Math.min(0.65, tapered)))
    }
  }
})

test('the taper uses log distance to the top 5% boundary and clips the combined correction only once', () => {
  for (const [x, w] of [
    [0, 1],
    [0.7, 1],
    [1.45, 0.5],
    [2.2, 0],
    [9, 0],
  ]) {
    close(windowWeight(x, 0), w)
    close(windowWeight(-x, 0.25), 0.25 + 0.75 * w)
  }
  const q = new Float64Array(32).fill(1 / 16, 0, 16)
  const columns = zero().map(() => new Float64Array(q.length))
  columns[0].set([20, -20, 0])
  columns[8].set([-20, 30, -20])
  columns[8][31] = 100
  const before = q.slice()
  close(cutoff(q), 1 / 16)
  close(cutoff(q.with(0, 0.25).with(1, 0.125)), 0.125)
  const { full, historical } = maps(q, columns, rule)
  assert.deepEqual(q, before)
  for (const [j, expected] of [0, 0.65, -0.65].entries()) close(Math.log(full[j] / full[3]), expected)
  for (const [j, expected] of [0.65, -0.65, 0].entries())
    close(Math.log(historical[j] / historical[3]), expected)
  for (const p of [full, historical]) {
    close(total(p), 1)
    assert.equal(p[31], 0)
  }
  const off = maps(q, columns, { ...rule, weights: zero() })
  assert.deepEqual(off.full, before)
  assert.deepEqual(off.historical, before)
  assert.notEqual(off.full, q)
  assert.notEqual(off.historical, q)
})

test('invalid priors, overlapping fits, motion dimensions and weights are rejected', () => {
  const data = prior()
  for (const [name, x] of Object.entries(data)) {
    for (const invalid of [x.slice(1), x.with(0, NaN), x.with(0, Infinity)])
      assert.throws(() => issue([], { ...data, [name]: invalid }), /prior grid/)
  }
  assert.throws(() => issue([], { ...data, errors: data.errors.with(0, -1) }), /prefix/)
  assert.throws(() => warpField(cells, fit, [], start + 1, data), /prefix/)
  assert.throws(() => warpField(cells, fit, [], Date.UTC(2015, 0), data), /prefix/)
  const modes = issue()(start).modes
  assert.throws(() => move(modes.slice(1), zero()))
  assert.throws(() => move(modes.with(2, { theta: new Float64Array(12) }), zero()))
  for (const length of [0, 5, 7])
    assert.throws(() =>
      move(
        modes.map(() => ({ theta: new Float64Array(length) })),
        zero(),
      ),
    )
  assert.throws(() => move(modes.with(3, { theta: modes[3].theta.with(0, NaN) }), zero()))
  for (const weights of [zero().slice(1), zero().with(0, Infinity), zero().with(1, NaN)]) {
    assert.throws(() => move(modes, weights))
    assert.throws(() => validate({ ...rule, weights }))
  }
  for (const invalid of [
    { tail: 0.5 },
    { emphasis: -1 },
    { emphasis: NaN },
    { weights: zero().with(4, -2.001) },
  ])
    assert.throws(() => validate({ ...rule, ...invalid }))
})

test('a usable cutoff, finite active projections and one value per cell per mode are required', () => {
  const q = new Float64Array(32).fill(1 / 32)
  const columns = zero().map(() => new Float64Array(q.length))
  assert.throws(() => cutoff(new Float64Array(32).fill(1, 0, 1)))
  assert.throws(() => maps(q, columns.slice(1), rule))
  assert.throws(() => maps(q, columns.with(1, new Float64Array(33)), rule))
  for (const cut of [0, -1, NaN, Infinity]) assert.throws(() => maps(q, columns, rule, cut))
  for (const value of [NaN, Infinity, -Infinity]) {
    assert.throws(() => maps(q, columns.with(0, columns[0].with(0, value)), rule))
    assert.throws(() => maps(q.with(0, value), columns, rule, 1 / 32))
  }
  assert.throws(() => maps(q.with(0, -0.5), columns, rule, 1 / 32))
})
