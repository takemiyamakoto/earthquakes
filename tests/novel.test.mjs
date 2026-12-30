import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Cells } from '../src/outlook.ts'
import { day } from '../src/feed.ts'
import { prepare } from '../src/response.ts'
import { initial } from '../scripts/train-response.mjs'
import { existsSync } from 'node:fs'
import { design, issue, occupancy, shape, width } from '../src/novel.ts'
import { field } from '../src/novel-geometry.ts'
import { updatedFit } from '../src/deform.ts'

const cells = new Cells(96)
const start = Date.UTC(2024, 0)
const at = (n) => start + n * day
const event = (n, mag, lon = 179.96) => ({ id: String(n), time: at(n), lat: 1.1, lon, mag })
const patch = {
  origin: [0, 180, 150],
  axes: [
    [0, 0, 1],
    [-1, 0, 0],
    [0, -1, 0],
  ],
  spread: [130, 45],
  sigma: 24,
  weight: 1,
  coef: [2, 0.12, -0.1, 0.0007, -0.002, 0.002],
  n: 65,
}
const fit = { fit: { years: [1973, 2023], events: 65 }, patches: [patch] }
const zero = () => new Float64Array(cells.n)
const base = zero().fill(1 / cells.n)
const prior = new Float64Array(2 * cells.n)
const events = [
  event(-2, 4.1),
  event(0.1, 5),
  event(0.9, 4.2),
  event(2, 5.1),
  event(11, 4.5, -179.9),
  event(12, 4.9),
]
const b = { history: Array(12).fill(0), activity: Array(12).fill(-0.15), shape: Array(12).fill(0.035) }
function make(events, end = 31) {
  const large = events.filter((e) => e.mag >= 4.8)
  const data = prepare(
    cells,
    base,
    fit,
    large.filter((e) => e.time < start),
    large.filter((e) => e.time >= start),
    start,
    at(end),
  )
  return design(cells, fit, data, prior, events, initial())
}
test('no source, occupancy label or shape movement enters before its UTC issue', () => {
  const trial = make(events)
  for (const t of [0, 1, 2, 12, 13, 14, 31, 2, 1]) {
    const prefix = make(
      events.filter((e) => e.time < at(t)),
      t,
    )
    const f = trial.frame(t),
      expected = prefix.frame(t)
    assert.deepEqual(issue(f, b), issue(expected, b))
    assert.deepEqual(shape(f, b), shape(expected, b))
    assert.deepEqual(f.seen, expected.seen)
    const p = issue(f, b)
    assert(Math.abs(p.reduce((s, x) => s + x) - 1) < 1e-9 && p.every((x) => x > 0))
  }
  assert.equal(trial.frame(1).seen.size, 1)
  assert.equal(trial.frame(31).seen.size, 0)
  assert.deepEqual(shape(trial.frame(0), b), shape(trial.frame(13), b))
  assert.notDeepEqual(shape(trial.frame(13), b), shape(trial.frame(14), b))
})

test('the same deformation coefficients generate the map changes and 3D fit', () => {
  const f = make(events).frame(14)
  const fixed = issue(f, b, true)
  const adjusted = issue(f, b)
  assert.notDeepEqual(fixed, adjusted)
  assert.deepEqual(fixed, issue(f, { ...b, shape: Array(12).fill(0) }))
  const step = shape(f, b)
  const eps = 1e-4
  const withStep = (sign) =>
    field(
      cells,
      updatedFit(fit, {
        theta: step.theta.map((x) => sign * eps * x),
        rates: step.rates,
      }),
    ).mass
  const up = withStep(1),
    down = withStep(-1)
  const x = new Float64Array(width)
  let largest = 0
  for (let i = 0; i < cells.n; i++) {
    if (up[i] + down[i] < 1e-7) continue
    const numerical = Math.log((up[i] + 1 / cells.n) / (down[i] + 1 / cells.n)) / (2 * eps)
    f.features(i, x)
    const analytic = b.shape.reduce((s, w, j) => s + w * x[24 + j], 0)
    largest = Math.max(largest, Math.abs(analytic))
    assert(Math.abs(numerical - analytic) < 1e-5)
  }
  assert(largest > 1e-4)
})

test('occupancy counts distinct months separately by magnitude and ignores the end date', () => {
  const rows = [event(-1, 4.79), event(1, 4.8), event(2, 5.8), event(3, 4.3), event(31, 4.5)]
  const c = occupancy(cells, rows, at(-1), at(31))
  const i = cells.index(1.1, 179.96)
  assert.equal(c[i], 1)
  assert.equal(c[cells.n + i], 2)
  assert.throws(() => occupancy(cells, rows.toReversed(), at(-1), at(31)))
})

test(
  'paired compression preserves the regularized regression moments before Makoto quantization',
  {
    skip: !existsSync('.cache/footprint/history.csv') && 'requires the historical training cache',
  },
  async () => {
    const { compress } = await import('../scripts/train-novel.mjs')
    const a = Float64Array.from({ length: 144 }, (_, j) => (j % 13 === 0 ? 3 : 0.2))
    const g = Float64Array.from({ length: 12 }, (_, j) => 0.2 * j - 1)
    const { x, y } = compress(a, g)
    const mean = (f) => x.reduce((s, r, i) => s + f(r, y[i]), 0) / x.length
    for (let j = 0; j < 12; j++) {
      assert.equal(
        mean((r) => r[j]),
        0,
      )
      assert(Math.abs(mean((r, v) => r[j] * v) - g[j]) < 1e-10)
      for (let k = 0; k < 12; k++) assert(Math.abs(mean((r) => r[j] * r[k]) - a[j * 12 + k]) < 1e-10)
    }
  },
)
