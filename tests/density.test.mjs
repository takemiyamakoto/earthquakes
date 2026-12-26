import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { dot, R, rad } from '../src/catalog.ts'
import { densityGrid, profile } from '../src/density.ts'
import { ecef, height } from '../src/patches.ts'

const near = (a, b, tolerance = 1e-8) => assert.ok(Math.abs(a - b) <= tolerance, `${a} differs from ${b}`)

// Evaluate the three normalized factors in docs/methods.md directly, with
// no footprint rejection or expansion of the quadratic along a vertical.
function direct(patches, events, position) {
  const at = ecef(position)
  const normal = (x, sigma) => Math.exp(-0.5 * (x / sigma) ** 2) / (Math.sqrt(2 * Math.PI) * sigma)
  let total = 0
  for (const p of patches) {
    const delta = ecef(p.origin).map((v, i) => at[i] - v)
    const [u, v, w] = p.axes.map((axis) => dot(delta, axis))
    total += p.weight * normal(u, p.spread[0]) * normal(v, p.spread[1]) * normal(w - height(p, u, v), p.sigma)
  }
  return total * events * 1e6
}

test('the vertical profile uses each stored weight and positive-down depth in km', () => {
  const p = {
    origin: [0, 0, 100],
    axes: [
      [0, 1, 0],
      [0, 0, 1],
      [1, 0, 0],
    ],
    coef: [8, 0, 0, 0, 0, 0],
    spread: [40, 20],
    sigma: 5,
    weight: 0.2,
    sheet: false,
  }
  const values = profile([p, { ...p, sheet: true, weight: 0.3 }], 1000, 0, 0)
  assert.equal(values.length, 701)
  assert.equal(values.indexOf(Math.max(...values)), 92)
  near(values[92], (500 * 1e6) / ((2 * Math.PI) ** 1.5 * 40 * 20 * 5))
  near(values[97], values[92] * Math.exp(-0.5))
  assert(values[137] > 0, 'the point profile retains the tails')
})

test('the display grid spans exact limits and interpolates across the dateline', () => {
  const { nx, ny, nz, position, values } = densityGrid([], 0, 0, 179.9, 100, 30)
  assert.deepEqual([nx, ny, nz], [9, 9, 25])
  assert(values instanceof Float32Array && values.length === nx * ny * nz)
  assert(values.every((v) => v === 0))
  assert.deepEqual(position(4, 4, 24), [0, 179.9, 700])
  near(position(5.5, 4, 0)[1], 179.9 + 37.5 / R / rad - 360)
  near(position(4, 8, 0)[0], 100 / R / rad)
  near(position(4, 0, 0.5)[2], 350 / 24)
  assert.throws(() => densityGrid([], 0, 0, 0, 100, 0), RangeError)
})

test('sampled curved mixture matches direct ECEF evaluation at the surface and at depth', () => {
  const { patches, fit } = JSON.parse(readFileSync(new URL('../public/data/structures.json', import.meta.url)))
  const { values, nx, ny, nz, position } = densityGrid(patches, fit.events, -20, -176, 950, 35)
  const line = profile(patches, fit.events, -20, -176)
  for (let k = 0; k < nz; k++) {
    for (const [i, j] of [
      [27, 29],
      [28, 28],
      [16, 15],
      [0, 48],
      [56, 0],
    ]) {
      const expected = direct(patches, fit.events, position(i, j, k))
      near(values[i + nx * (j + ny * k)], expected, 1e-8 + 1e-6 * expected)
      if (i === 28 && j === 28) near(line[k * 35], expected)
    }
  }
})
