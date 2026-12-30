import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { xyz } from '../src/catalog.ts'
import { spatialKernel } from '../src/learning-geometry.ts'
import { Cells } from '../src/outlook.ts'

const cells = new Cells(240)
const mid = cells.index(0.2, 0.2)
const patch = (cell, depth, bend = 0) => {
  const lat = cells.lat[cell],
    lon = cells.lon[cell]
  return {
    origin: [lat, lon, depth],
    axes: [xyz(0, lon + 90), xyz(lat + 90, lon), xyz(-lat, lon + 180)],
    coef: [0, 0, 0, bend, 0, 0],
    spread: [15, 10],
    sigma: 8,
    n: 100,
    weight: 1 / 3,
  }
}
const model = (...patches) => ({ fit: { events: patches.length * 100, years: [1973, 2023] }, patches })
const close = (x, y) => assert.ok(Math.abs(x - y) < 1e-12, x + ' vs ' + y)
function valid(points) {
  assert.ok(points.length > 0)
  assert.equal(new Set(points.map((p) => p.cell)).size, points.length)
  assert.ok(points.every((p) => Number.isInteger(p.cell) && p.cell >= 0 && p.cell < cells.n))
  for (const key of ['radial', 'geometry']) {
    assert.ok(points.every((p) => p[key] > 0))
    close(
      points.reduce((s, p) => s + p[key], 0),
      1,
    )
  }
}

test('fitted depth overlap favors the matching side at equal distances and responds to curvature', () => {
  const run = (left, right, bend = 0) => {
    const fit = model(patch(mid - 1, left), patch(mid, 50, bend), patch(mid + 1, right))
    const points = spatialKernel(cells, fit)(cells.lat[mid], cells.lon[mid], 7)
    valid(points)
    return points.filter((p) => Math.abs(p.cell - mid) <= 1)
  }
  const [a, b, c] = run(50, 400)
  const reverse = run(400, 50)
  close(a.radial, c.radial)
  assert.ok(a.geometry > c.geometry)
  close(reverse[0].geometry, c.geometry)
  close(reverse[2].geometry, a.geometry)
  const curved = run(50, 400, 0.01)
  close(curved[1].radial, b.radial)
  assert.ok(Math.abs(curved[1].geometry - b.geometry) > 1e-6)
})

test('unsupported epicenters revert to the same radial forecast and the footprint broadens with magnitude', () => {
  const run = spatialKernel(cells, model(patch(mid, 50)))
  const small = run(-35, 130, 4.8),
    big = run(-35, 130, 8.5)
  for (const points of [small, big, run(90, 0, 6), run(-90, 0, 4.8)]) {
    valid(points)
    assert.ok(points.every((p) => p.radial === p.geometry))
  }
  assert.ok(big.length > small.length)
  assert.deepEqual(run(-35, 130, 9), big)
  assert.throws(() => run(91, 0, 6), RangeError)
  assert.throws(() => run(15, NaN, 6), RangeError)
  assert.throws(() => run(20, 10, Infinity), RangeError)
  assert.throws(() => spatialKernel(cells, { fit: { years: [2000, 2024] }, patches: [] }), RangeError)
  const coarse = new Cells(8)
  const single = spatialKernel(coarse, model())(0, 0, 4.8)
  assert.deepEqual(single, [{ cell: coarse.index(0, 0), radial: 1, geometry: 1 }])
})

test('Direct volume produces normalized equivalent footprints across the antimeridian', () => {
  const fit = JSON.parse(readFileSync(new URL('../public/data/direct-volume.json', import.meta.url)))
  const run = spatialKernel(cells, fit)
  const a = run(-20, 180, 7),
    b = run(-20, -180, 7)
  valid(a)
  valid(b)
  assert.ok(a.some((p) => cells.lon[p.cell] > 179))
  assert.ok(a.some((p) => cells.lon[p.cell] < -179))
  assert.deepEqual(
    a.map((p) => p.cell),
    b.map((p) => p.cell),
  )
  for (const [i, p] of a.entries()) {
    close(p.radial, b[i].radial)
    close(p.geometry, b[i].geometry)
  }
  const [lat, lon] = fit.patches[0].origin
  const near = run(lat, lon, 6.4)
  valid(near)
  assert.ok(near.some((p) => Math.abs(p.radial - p.geometry) > 1e-6))
  assert.deepEqual(near, run(lat, lon, 6.4))
})
