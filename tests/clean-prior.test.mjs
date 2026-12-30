import assert from 'node:assert/strict'
import { existsSync } from 'node:fs'
import { test } from 'node:test'
import { Cells } from '../src/outlook.ts'
import { historySha256, prior, priorFromRows } from '../scripts/clean-prior.mjs'

const cells = new Cells(48)
const report = (time, depth, mag = 4.8, lon = 10) => ({ time, depth, mag, lat: 0, lon })
const index = 10 * cells.index(0, 10)
const start = Date.UTC(2004, 0),
  end = Date.UTC(2016, 0)
const make = (rows) => priorFromRows(2016, cells, rows)

test('the reporting prior uses the exact 12-year prefix and valid depths', () => {
  for (const year of ['2022', 2002, 2015, 2026]) assert.throws(() => prior(year, cells), RangeError)
  const valid = [report(start, 0), report(end - 1, 699.99, 4)]
  const full = [
    report(start - 1, 22),
    ...valid.slice(0, 1),
    report(start + 1, null),
    report(start + 2, -1),
    report(start + 3, 701),
    report(start + 4, 13, 3.9),
    valid[1],
    report(end, 55),
  ]
  const actual = make(full)
  assert.deepEqual(actual, make(valid))
  assert(actual instanceof Float32Array)
  assert.equal(actual.length, 10 * cells.n)
  assert.deepEqual([...actual.slice(index + 8, index + 10)], [1, 1])
  assert.throws(() => make(valid.reverse()), /chronological/)
  assert(make([]).every((x) => x === 0))
})

test('reporting uses first per bin but geometry accepts a later non-pinned report once per month', () => {
  const rows = [5, 10, 33, 35, 100, 150, 350, 700].map((z, m) => report(Date.UTC(2014, m), z))
  rows.push(report(end - 4, 10), report(end - 3, 10, 4.79))
  const base = make(rows)
  assert.deepEqual([...base.slice(index + 8, index + 10)], [0, 0])
  const actual = make([...rows, report(end - 2, 10.01), report(end - 1, 50), report(end - 1, 199.999, 4.79)])
  base[index + 8] = base[index + 9] = 1
  assert.deepEqual(actual, base)
})

test('sparse-cell log ratios shrink hierarchically and half-lives distinguish a recent change', () => {
  const v = make([report(end - 1, 10)])
  const w = 2 ** (-0.5 / 72),
    r = 2 ** (-0.5 / 12)
  const broad = 12 / (12 + w),
    local = 5 / (5 + w),
    own = 3 / (3 + w)
  const change = 0.5 * (Math.log(8 / (8 + r)) + Math.log(4 / (4 + r)))
  const expected = Float32Array.from([
    Math.log(broad),
    Math.log(local),
    Math.log(own),
    change,
    0,
    0,
    0,
    0,
    0,
    0,
  ])
  assert.deepEqual(v.slice(index, index + 10), expected)
  const old = make([report(start, 10)])
  assert(old[index + 3] > v[index + 3])
})

test('spatial reporting smooths across the antimeridian from cell centers', () => {
  const grid = new Cells(120)
  const east = grid.index(0, 179.99),
    west = grid.index(0, -179.99)
  assert.notEqual(east, west)
  const fit = (lon) => priorFromRows(2016, grid, [report(end - 1, 10, 4.2, lon)])
  const v = fit(179.99)
  assert.deepEqual(fit(grid.lon[east]), v)
  assert(v[10 * west + 4] < 0 && v[10 * west + 5] < 0)
  assert(Math.abs(v[10 * west + 6]) < 1e-7)
  assert(v[10 * east + 6] < 0)
})

test(
  'the pinned 2024 reporting features are finite and support distinct observed months',
  {
    skip: !existsSync('.cache/footprint/history.csv') && 'requires the historical training archive',
  },
  () => {
    assert.equal(historySha256, 'b420d85563ab0bf383025fc9f0b58d944d8b7c022754e6a2014f607c647aa354')
    const v = prior(2024, new Cells(240))
    const totals = [0, 0]
    for (let i = 0; i < v.length; i++) {
      if (i % 10 < 8) assert(Math.abs(v[i]) <= 2.5)
      else {
        assert(Number.isInteger(v[i]) && v[i] >= 0 && v[i] <= 144)
        totals[(i % 10) - 8] += v[i]
      }
    }
    assert.deepEqual(totals, [15899, 58656])
  },
)
