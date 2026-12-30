import assert from 'node:assert/strict'
import { test } from 'node:test'
import { contrast } from '../src/clean-geometry.ts'
import { day } from '../src/feed.ts'
import { activity, gatedField, gatedShape, partition } from '../src/gate-field.ts'
import { dimensions, predictors } from '../src/gate-features.ts'
import { clamp, context, validatePolicy } from '../src/gate-policy.ts'
import { displacement, scale } from '../src/novel-geometry.ts'
import { Cells } from '../src/outlook.ts'

const start = Date.UTC(2016, 0)
const close = (a, b) => assert(Math.abs(a - b) < 1e-11, a + ' vs ' + b)
const gates = (x) => Array(12).fill(x)
const dir = (...theta) => ({ theta: Float64Array.from(theta) })
const proposals = [
  dir(2, 1, 2, 1, -2, 1),
  dir(1, 2, -2, 2, 1, 1),
  dir(1, 2, -1, 0, 1, 1),
  dir(-2, 1, 2, 0, -1, -1),
]
const signed = [1, 2, 3, -3, 1, -1, 3, 1, 2, 1, 1, 1]

test('gradient agreement uses the raw group dot product before applying signed weights', () => {
  const [hSplit, hSame, rSplit, rSame] = partition(proposals, signed)
  // Opposite learned signs still share the agreeing offset. The slope
  // vector stays intact even though the first coordinates agree.
  const units = (row) => Array.from(row, (v) => v / scale)
  assert.deepEqual(units(hSame), [-1, 0, 0, 1, -7, 2])
  assert.deepEqual(units(hSplit), [0, 4, 2, 0, 0, 0])
  // Orthogonal weekly slopes have zero dot product, hence no agreement.
  assert.deepEqual(units(rSplit), [1, 3, 1, 0, 1, 1])
  assert.deepEqual(units(rSame), [0, 0, 0, 0, 0, 0])
})

test('the twelve gates independently attenuate the right coefficient groups on each patch', () => {
  const dirs = proposals.map((d) => dir(...d.theta, 1, 2, 3, 4, 5, 6))
  const motions = partition(dirs, signed)
  assert.deepEqual(gatedShape(motions, gates(1)), displacement(dirs, signed))
  assert.deepEqual(gatedShape(motions, gates(0)), { theta: new Float64Array(12), rates: new Float64Array(2) })
  const keep = gates(0)
  keep[1] = 0.5 // Historical slope with conflicting gradients on the first patch.
  keep[11] = 0.25 // Weekly curvature with agreeing gradients on the second patch.
  const shape = gatedShape(motions, keep)
  assert.deepEqual(
    Array.from(shape.theta, (v) => v / scale),
    [0, 2, 1, 0, 0, 0, 0, 0, 0, 3, 3.75, 4.5],
  )
  assert.deepEqual(gatedShape(motions, gates(1)), displacement(dirs, signed))
})

test('weekly geometry is causal and its gated projection matches the displayed displacement', () => {
  const cells = new Cells(96),
    n = cells.n,
    i = cells.index(0, 179.9)
  const fit = {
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
  const prior = new Float32Array(10 * n),
    history = new Float32Array(12 * n)
  prior[10 * i + 8] = 4
  history[12 * i] = Math.log1p(3)
  const issue = (reports) =>
    gatedField(cells, fit, reports, new Float64Array(n).fill(1 / n), history, prior, signed, start)
  const event = { time: start, mag: 4.8, lat: 0, lon: 179.9 }
  const frame = issue([event, { ...event, time: start + 7 * day, mag: 4.5 }])
  const first = frame(start)
  assert.equal(frame(start + 6 * day), first)
  assert.deepEqual(first.features, issue([])(start).features)
  const next = frame(start + 7 * day)
  assert.equal(next.since, start + 7 * day)
  assert.deepEqual(next.features, issue([event])(next.since).features)
  assert.notDeepEqual(next.features, first.features)
  assert.deepEqual(frame(start).features, first.features)
  const keep = Array.from({ length: 12 }, (_, k) => (k + 1) / 12)
  const { theta } = gatedShape(next.motions, keep)
  const projected = contrast(cells, fit).project(theta).projected
  let changed = 0
  for (let j = 0; j < n; j++) {
    const s = j === i ? Math.expm1(history[12 * i]) : 0
    const trust = Math.sqrt((0.15 + s) / (2 + s))
    for (let g = 0; g < 3; g++) {
      let combined = 0
      for (let k = g; k < 12; k += 3) combined += next.features[12 * j + k] * keep[k]
      close(combined, trust * projected[3 * j + g])
      if (Math.abs(combined) > 1e-8) changed++
    }
  }
  assert(changed > 0)
  for (const t of [start - 1, start - day, start + 1, NaN]) assert.throws(() => frame(t), RangeError)
})

test('activity observes only prior UTC days and keeps the daily maximum per band', () => {
  const cells = new Cells(48),
    i = cells.index(0, 12),
    n = cells.n
  const report = (dt, mag) => ({ time: start + dt, mag, lat: cells.lat[i], lon: cells.lon[i] })
  const reports = [
    report(-28 * day - 1, 9),
    report(-28 * day, 4.4),
    report(-2 * day - 1, 5),
    report(-2 * day, 4.4),
    report(-day, 4.4),
    report(-3, 3.99),
    report(-2, 4),
    report(-1, 4.8),
    report(0, 9),
    report(day - 1, 4.4),
    report(day, 9),
  ]
  const get = activity(cells, reports, start, start + 3 * day)
  const values = (t) => [0, 1, 2, 3].map((k) => get(t)[k * n + i])
  const m = 10 ** (0.45 * (4.8 - 5))
  // Recent small, recent large, older small, older large.
  assert.deepEqual(values(0), [2, m, 1, 1])
  assert.deepEqual(values(1), [2, 4 + m, 1, 1])
  assert.deepEqual(values(2), [1, 8, 2, 1 + m])
  assert.deepEqual(
    get(0),
    activity(
      cells,
      reports.filter((r) => r.time < start),
      start,
      start + day,
    )(0),
  )
  assert.deepEqual(get(1), activity(cells, [...reports, ...reports].reverse(), start, start + 3 * day)(1))
  for (const t of [-1, 0.25, 3, NaN]) assert.throws(() => get(t), RangeError)
})

test('activity decays in km across the antimeridian and stops outside the 190 km footprint', () => {
  const cells = new Cells(160),
    east = cells.index(0, 179.9),
    west = cells.index(0, -179.9)
  const map = (lon) =>
    activity(cells, [{ time: start - 1, lat: cells.lat[east], lon, mag: 4.4 }], start, start + day)(0)
  const x = map(179.9),
    y = map(-179.9)
  assert(east !== west && x[east] > x[west] && x[west] > 0)
  close(x[east], y[west])
  close(x[west], y[east])
  const km =
    6371 *
    2 *
    Math.asin(
      Math.cos((cells.lat[east] * Math.PI) / 180) *
        Math.abs(Math.sin(((cells.lon[west] - 179.9) * Math.PI) / 360)),
    )
  assert(km < 190)
  close(x[west], Math.exp(-0.5 * (km / 55) ** 2))
  assert.equal(x[cells.index(0, -177)], 0)
})

test('predictors preserve signed projection and combine only the receiving cell’s prior and activity', () => {
  const n = 120,
    i = 4
  const quality = Float32Array.from({ length: 12 * n }, (_, j) => j)
  const projection = Float64Array.from(quality, (j) => -j)
  const a = new Float64Array(4 * n),
    prior = new Float32Array(10 * n),
    history = new Float32Array(12 * n)
  const x = new Float64Array(dimensions).fill(NaN)
  for (let k = 0; k < 4; k++) a[k * n + i] = 2 ** (k + 1) - 1
  prior.set([-1, 0.25, 0.5, 99, -0.5, 0.25, -1, 99, 99, 99], 10 * i)
  history[12 * i + 5] = 0.25
  function encode(p) {
    predictors(i, p, quality, a, prior, history, projection, x)
  }
  encode(Math.exp(4.5) / n)
  assert.equal(dimensions, 36)
  assert.deepEqual([...x.slice(0, 12)], [...quality.slice(12 * i, 12 * i + 12)])
  assert.deepEqual(x.slice(24), projection.slice(12 * i, 12 * i + 12))
  const l = Math.log(2)
  const expected = [l, 2 * l, 3 * l, 4 * l, 1.5, 0.5, 4.5 * l, 10.5 * l, 2.5 * l, -15 * l, -1.5, -0.375]
  expected.forEach((v, j) => close(x[12 + j], v))
  encode(1e-20)
  assert.equal(x[16], -3)
  assert.equal(x[17], 0)
  close(x[18], -9 * l)
})

test('receiver context distinguishes zone, agreement and sign including exact ties', () => {
  for (const [near, a, zone] of [
    [0.45, 0.1, 0],
    [0.449, 0.1, 1],
    [0.449, 0.099, 2],
  ]) {
    for (const [h, r, k] of [
      [1, -2, 0],
      [2, -1, 1],
      [-1, -2, 2],
      [1, 2, 3],
      [1, -1, 0],
      [0, 1, 1],
      [0, 0, 0],
    ]) {
      assert.equal(context(near, a, h, r), 4 * zone + k)
      assert.equal(context(near, a, r, h), 4 * zone + k)
    }
  }
  assert.deepEqual([-10, -3, -1, 0, 1, 3, 10].map(clamp), [-3, -3, -1, 0, 1, 3, 3])
})

test('invalid proposals, policies, gate values and activity windows are rejected', () => {
  const motions = partition(proposals, signed)
  const policy = { level: Array(24).fill(0), gate: gates(0), receive: gates(1), tilt: 0 }
  validatePolicy(policy)
  for (const dirs of [proposals.slice(1), [...proposals.slice(1), dir(1)], Array(4).fill(dir(1, 2))])
    assert.throws(() => partition(dirs, signed))
  for (const b of [signed.slice(1), signed.with(1, NaN), signed.with(5, Infinity)])
    assert.throws(() => partition(proposals, b))
  assert.throws(() => gatedShape(motions.slice(1), gates(1)))
  assert.throws(() => gatedShape(motions.with(1, new Float64Array(12)), gates(1)), /movement gate/)
  assert.throws(() => gatedShape(motions.map((m) => m.slice(1)), gates(1)), /movement gate/)
  for (const invalid of [Infinity, -Infinity, NaN]) {
    const proposal = dir(...proposals[3].theta.with(4, invalid))
    assert.throws(() => partition(proposals.with(3, proposal), signed), /proposals/)
    assert.throws(() => gatedShape(motions.with(2, motions[2].with(3, invalid)), gates(0)), /movement gate/)
  }
  for (const b of [
    gates(0).slice(1),
    gates(0).with(1, -0.01),
    gates(1).with(7, 1.01),
    gates(1).with(6, NaN),
  ]) {
    assert.throws(() => gatedShape(motions, b))
    for (const k of ['gate', 'receive']) assert.throws(() => validatePolicy({ ...policy, [k]: b }))
  }
  for (const level of [policy.level.slice(1), policy.level.with(1, Infinity)])
    assert.throws(() => validatePolicy({ ...policy, level }))
  for (const [a, b] of [
    [start, start],
    [start + 1, start + day],
    [start, start + day + 1],
    [start, start - day],
    [NaN, start + day],
    [start, NaN],
  ])
    assert.throws(() => activity(new Cells(4), [], a, b), /activity window/)
})
