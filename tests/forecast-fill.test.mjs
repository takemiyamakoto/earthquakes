import assert from 'node:assert/strict'
import test from 'node:test'
import { rad } from '../src/catalog.ts'
import { forecastBands, localOdds } from '../src/forecast-fill.ts'
import { Cells } from '../src/outlook.ts'

const cells = new Cells(60)

test('local odds sum both sides of the dateline, including unshaded cells, before adjusting for clustering', () => {
  const rate = new Float64Array(cells.n),
    usual = new Float64Array(cells.n)
  const east = cells.index(0, 179.9),
    west = cells.index(0, -179.9)
  rate[east] = 0.4
  rate[west] = 0.02
  usual[east] = 0.2
  usual[west] = 0.02
  rate[cells.index(0, 0)] = 1
  const p = localOdds({ rate, usual }, cells, 0, 180, 2)
  assert(Math.abs(p - (1 - Math.exp(-0.32))) < 1e-12)
})
const center = (ring) => {
  const [x, y, z] = [0, 1, 2].map((i) => ring.reduce((s, p) => s + p[i], 0) / ring.length)
  return cells.index(Math.asin(z) / rad, Math.atan2(y, x) / rad)
}

test('forecast shading keeps the busiest 90% of expected events across the dateline', () => {
  const rate = new Float64Array(cells.n)
  const east = cells.index(40, 179.9),
    west = cells.index(40, -179.9)
  rate[east] = 6
  rate[west] = 3
  rate[cells.index(0, 0)] = 1
  const bands = forecastBands({ rate }, cells)
  assert.deepEqual(bands.flat().map(center), [west, east])
  assert.equal(bands[0].length, 1)
  assert.equal(bands.at(-1).length, 1)
  for (const ring of bands.flat()) {
    assert(ring.every(([x]) => x < 0))
    const [sw, se, ne] = ring
    const span = Math.acos((sw[0] * se[0] + sw[1] * se[1]) / (1 - sw[2] ** 2))
    assert(Math.abs(span * (ne[2] - sw[2]) - (4 * Math.PI) / cells.n) < 1e-12)
  }
})

test('a polar cell follows the latitude arc and an empty forecast leaves no shading', () => {
  const rate = new Float64Array(cells.n)
  assert.equal(forecastBands({ rate }, cells).flat().length, 0)
  rate[0] = 1
  const [ring] = forecastBands({ rate }, cells).flat()
  assert.equal(center(ring), 0)
  assert(ring.length > 4)
  assert.equal(ring[0][2], -1)
})
