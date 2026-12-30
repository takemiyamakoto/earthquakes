import assert from 'node:assert/strict'
import { test } from 'node:test'
import { support } from '../scripts/support-prior.mjs'
import { day } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'
import { recent } from '../src/support.ts'
import { maps } from '../src/support-maps.ts'
import { adapt, shiftMap } from '../src/support-shift.ts'

const cells = new Cells(48)
const i = cells.index(0, 12)
const start = Date.UTC(2004, 0),
  issue = Date.UTC(2016, 0)
const report = (time, depth, mag = 4.8) => ({ time, depth, mag, lat: cells.lat[i], lon: cells.lon[i] })
const local = (rows) => support(2016, cells, rows).slice(12 * i, 12 * i + 12)
const close = (a, b) => assert(Math.abs(a - b) < 1e-12, a + ' differs from ' + b)

test('history takes valid reports in the 12-year prefix and weights each magnitude band separately', () => {
  const valid = [report(start, 0), report(issue - 1, 45, 4)]
  const filtered = local([
    report(start - 1, 60),
    valid[0],
    report(start + day, 12, 3.99),
    report(issue - 5, null, 4),
    report(issue - 4, NaN, 4),
    report(issue - 3, -1, 4),
    report(issue - 2, 701, 4),
    valid[1],
    report(issue, 65),
  ])
  assert.deepEqual(filtered, local(valid))
  const old = Math.fround(Math.log1p(2 ** (-143.5 / 72)))
  const fresh = Math.fround(Math.log1p(2 ** (-0.5 / 72)))
  assert.deepEqual([...filtered.slice(0, 4)], [old, fresh, old, fresh])
  assert.throws(() => local(valid.reverse()))
})

test('a pinned first report counts for reporting and blocks later unpinned repeats in its cell-month', () => {
  const pins = [5, 10, 33, 35, 100, 350, 700].map((z, m) => report(Date.UTC(2015, m), z))
  const rows = pins.flatMap((e) => [e, report(e.time + day, 55)])
  assert.deepEqual(local(rows), local(pins))
  assert.deepEqual(local(rows).slice(0, 8), local([]).slice(0, 8))
  assert(local([report(issue - 1, 10)])[8] < 0)
  assert(local([report(issue - 1, 33)])[8] > 0)
  const first = Date.UTC(2015, 0)
  const both = local([report(first, 10), report(first + day, 15, 4.79), report(Date.UTC(2015, 1), 50)])
  assert(both[0] > 0 && both[1] > 0)
})

test('support kernels reach across the antimeridian from the actual epicenter', () => {
  const grid = new Cells(120)
  const west = grid.index(0, -179.99),
    east = grid.index(0, 179.99)
  assert.notEqual(west, east)
  const field = (lon) => support(2016, grid, [{ ...report(issue - 1, 50), lat: grid.lat[east], lon }])
  const near = field(179.99)
  assert(near[12 * west] > 0 && near[12 * west] < near[12 * east])
  assert(near[12 * west + 2] > near[12 * west])
  assert(near[12 * west] > field(grid.lon[east])[12 * west])
  assert.equal(near[12 * grid.index(0, -175)], 0)
})

test('rolling evidence uses the preceding 91 days with one contribution per cell, band and week', () => {
  const at = (lag, mag = 4.8) => ({ time: issue - lag, mag, lat: cells.lat[i], lon: cells.lon[i] })
  const counts = recent(
    cells,
    [
      at(91 * day + 1, 4),
      at(91 * day),
      at(70 * day, 3.99),
      at(7 * day + 1),
      at(7 * day),
      at(6 * day, 4),
      at(day, 4.79),
      at(1),
      at(0, 4),
      at(-1, 4),
    ],
    issue,
  )
  close(counts[i], 2 ** (-12 / 5) + 2 ** (-1 / 5) + 1)
  assert.equal(counts[cells.n + i], 1)
  assert.equal(counts.filter(Boolean).length, 2)
  assert(recent(cells, [at(0), at(-day)], issue).every((x) => x === 0))
  assert.throws(() => recent(cells, [at(day), at(2 * day)], issue), /ordering/)
})

const zeros = (n) => Array(n).fill(0)
const coefficients = () => ({ linear: zeros(20), evidence: zeros(4), signed: zeros(12) })
const base = Float64Array.of(0.2, 0.8, 0)
function checkMaps(result, offsets) {
  assert.deepEqual(Object.keys(result).sort(), Object.keys(offsets).sort())
  for (const [key, p] of Object.entries(result)) {
    assert.equal(p[2], 0)
    close(p[0] + p[1], 1)
    close(Math.log(p[0] / p[1] / (base[0] / base[1])), offsets[key])
  }
}

test('controls isolate the historical, rolling and unsigned terms while preserving the eligibility mask', () => {
  const model = coefficients(),
    fixed = coefficients()
  model.linear[0] = 0.1
  fixed.linear[0] = -0.05
  model.evidence[1] = 0.2
  model.evidence[2] = 0.3
  model.signed[5] = -0.4
  model.signed[6] = -0.6
  const result = maps(
    base,
    (cell, p, row) => {
      assert(p > 0)
      row.fill(0)
      if (cell !== 0) return 0
      for (const j of [0, 21, 22, 29, 30]) row[j] = 1
      return 0.15
    },
    { model, fixed },
  )
  checkMaps(result, { full: -0.25, off: 0.25, refitted: 0.1, staticUpdate: 0.05, unsigned: 0.75 })
})

test('reporting calibration vanishes at full support for the interaction and uses separate refit weights', () => {
  const prior = new Float32Array(30)
  prior[3] = prior[13] = -1
  const shift = { model: zeros(12), fixed: zeros(12) }
  shift.model[5] = 0.5
  shift.fixed[5] = -4
  const calibration = shiftMap(prior, (cell) => (cell === 0 ? 0.25 : 1), shift)
  assert.equal(calibration[0][1], 1)
  assert.equal(calibration[1][1], 1)
  const result = maps(base, () => 0, { model: coefficients(), fixed: coefficients() })
  checkMaps(adapt(result, calibration), {
    full: -0.375,
    off: -0.375,
    refitted: 2,
    staticUpdate: -0.375,
    unsigned: -0.375,
  })
})
