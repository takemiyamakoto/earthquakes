import assert from 'node:assert/strict'
import { test } from 'node:test'
import { annual, columns, quality } from '../scripts/gate-quality.mjs'
import { Cells } from '../src/outlook.ts'

const cells = new Cells(240)
const width = columns.length
const event = (options = {}) => ({
  id: 'a',
  time: '2003-12-05T12:00:00.000Z',
  lat: 0,
  lon: 179.9,
  mag: 4.8,
  depth: 10,
  quality: [],
  ...options,
})
function history(rows) {
  const past = new Map()
  for (let y = 1992; y < 2004; y++) past.set(y, annual(cells, y, rows))
  return past
}
const index = (e) => cells.index(e.lat, e.lon)
const at = (map, e, k) => map[width * index(e) + columns.indexOf(k)]

test('historical non-10 fractions keep one first report per UTC month and magnitude band', () => {
  const large = event(),
    small = event({ id: 'c', mag: 4.3, depth: 20 })
  const second = event({ id: 'b', depth: 35 })
  const later = event({ id: 'd', time: '2003-12-20T01:00:00.000Z', depth: 13, mag: 5 })
  const peers = [event({ id: 'e', lon: 0, depth: 15 }), event({ id: 'f', lon: 0, mag: 4.5 })]
  const selected = annual(cells, 2003, [large, small, ...peers])
  assert.deepEqual(annual(cells, 2003, [later, second, small, large, ...peers]), selected)
  const map = quality(cells, 2004, history([large, small, ...peers]))
  assert.equal(map.length, 73336 * 12)
  assert(map instanceof Float32Array)
  assert(at(map, large, 'largeNonTen') < 0)
  assert(at(map, large, 'smallNonTen') > 0)
  assert(at(map, large, 'smallLow') > 0)
  assert(at(map, large, 'smallShare') === 0)
  assert(at(map, peers[0], 'largeNonTen') > 0)
  assert(at(map, peers[0], 'smallLow') < 0)
})

test('sparse, missing and invalid historical fields stay neutral', () => {
  const sample = [
    event({ quality: [10, 80, 2, 0.5, undefined, 1, 0] }),
    event({ lon: 4, quality: [1, 40, NaN, 1, -1, 2, 10], depth: undefined }),
  ]
  const map = quality(cells, 2004, history(sample))
  assert(map.every((v) => v === 0))
  const past = history([])
  past.set(2002, new Map([[index(sample[0]), new Float64Array(24).fill(NaN)]]))
  assert.throws(() => quality(cells, 2004, past))
  assert.throws(() => quality(cells, 2005, past))
  assert.throws(() => quality(cells, 2026, past))
})

test('stratified network contrasts retain signs, shrink sparse cells and cross the antimeridian', () => {
  const high = event({ quality: [100, 300, 10, 2, 15, 25, 20] })
  const rest = Array.from({ length: 24 }, (_, k) =>
    event({ id: String(k), lon: k * 5 - 75, quality: [10, 20, 1, 0.5, k % 6 ? 2 : undefined, 3, 4] }),
  )
  const rows = [high, ...rest]
  const past = history(rows)
  const map = quality(cells, 2004, past)
  const west = event({ lon: -179.9 })
  assert.notEqual(index(high), index(west))
  for (const k of columns.slice(0, 8)) {
    const own = at(map, high, k)
    assert(own > 0 && own < 1, k)
    assert(at(map, west, k) > 0 && at(map, west, k) < own, k)
    assert(at(map, event({ lon: 90 }), k) === 0, k)
    assert(at(map, rest[1], k) < 0 || k === 'hasDepthError', k)
  }
  const earlier = history(rows.map((e) => ({ ...e, time: e.time.replace('2003', '2000') })))
  const old = quality(cells, 2004, earlier)
  assert(at(old, high, 'nst') < at(map, high, 'nst'))
  earlier.set(2004, past.get(2003))
  assert.deepEqual(quality(cells, 2004, earlier), old)
})
