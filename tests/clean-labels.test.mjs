import assert from 'node:assert/strict'
import { existsSync } from 'node:fs'
import { test } from 'node:test'
import { labels, labelsSha256 } from '../scripts/clean-labels.mjs'
import { day } from '../src/feed.ts'

const years = Array.from({ length: 10 }, (_, i) => 2004 + 2 * i)
const cached = ['geometry.csv', 'residual-run/.cache/footprint/geometry.csv'].some((path) =>
  existsSync('.cache/footprint/' + path),
)
const archive = { skip: !cached && 'requires the historical training archive' }

test('target labels accept only historical two-year training issues', () => {
  for (const year of [2002, 2005, '2004', 2022.5, 2024, NaN]) assert.throws(() => labels(year), RangeError)
  assert.equal(labelsSha256, '39033b8d11aa3495c49b78e290df4699c3d1e624f42c2e994e773ea14e1bae30')
})

test('the intersection and reverse-order sensitivity preserve distinct UTC cell months', archive, () => {
  const rows = years.flatMap(labels)
  assert.equal(rows.length, 65251)
  assert.equal(rows.filter((r) => r.ten).length, 22824)
  const seen = new Set(),
    seenNonTen = new Set()
  for (const r of rows) {
    const key = new Date(r.time).toISOString().slice(0, 7) + '/' + r.cell
    assert.equal(r.ten, r.depth === 10)
    assert.equal(r.first, !seen.has(key))
    assert.equal(r.firstNonTen, !r.ten && !seenNonTen.has(key))
    seen.add(key)
    if (!r.ten) seenNonTen.add(key)
  }
  assert.equal(seen.size, 42946)
  assert.equal(rows.filter((r) => r.first && !r.ten).length, 29507)
  assert.equal(seenNonTen.size, 30347)
  const later = rows.find((r) => r.id === 'usp000cgz9')
  assert(later.firstNonTen && !later.first && !later.ten)
  const pair = rows.filter((r) => r.time === Date.parse('2021-02-27T18:59:25.296Z'))
  assert.deepEqual(
    pair.map((r) => r.id),
    ['ak0212o88mof', 'ak0212o88mqd'],
  )
  assert.equal(pair[0].cell, pair[1].cell)
  assert(!pair[1].first)
})

test(
  'every label matches the response fitter day, cell and order',
  {
    skip:
      (!cached || !years.every((year) => existsSync('.cache/footprint/response/' + year + '.bin'))) &&
      'requires cached two-year training prefixes',
  },
  async () => {
    const { prefix } = await import('../scripts/response-prepare.mjs')
    for (const year of years) {
      const { days, start, end } = prefix(year)
      const expected = Array.from({ length: days.length }, () => [])
      for (const e of labels(year)) {
        assert(e.time >= start && e.time < end)
        expected[Math.floor((e.time - start) / day)].push(e.cell)
      }
      assert.deepEqual(
        expected,
        days.map((d) => d.observed),
      )
    }
  },
)
