import assert from 'node:assert/strict'
import test from 'node:test'
import { dot, R, rad, xyz } from '../src/catalog.ts'
import { densityGrid } from '../src/density.ts'
import { isoSurface } from '../src/isosurface.ts'
import { ecef, height } from '../src/patches.ts'
import { camera, cloud, geometry, inside, radius } from '../src/subsurface.ts'

const near = (a, b, tolerance = 1e-8) => assert.ok(Math.abs(a - b) < tolerance, `${a} != ${b}`)
const deep = (p, depth) => p.map((x) => x * (1 - depth / R))

test('camera turns about the selected site and projects depth downward at true scale', () => {
  for (const [lat, lon, tilt, turn] of [
    [-21, -179, 58, 27],
    [0, 180, 90, 0],
    [90, 0, 0, 0],
    [-90, 5, 70, -78],
  ]) {
    const [right, up, eye] = camera({ lat, lon, tilt, turn })
    for (const axis of [right, up, eye]) near(Math.hypot(...axis), 1)
    near(dot(right, up), 0)
    near(dot(right, eye), 0)
    near(dot(up, eye), 0)
    const p = xyz(lat, lon)
    near(dot(p, right), 0)
    near(dot(p, eye), Math.cos(tilt * rad))
    // The screen's vertical coordinate is minus the up projection.
    near((dot(p, up) - dot(deep(p, 630), up)) * R, 630 * Math.sin(tilt * rad))
  }
})

test('the cutaway and the eastward projection cross the date line at every depth', () => {
  const lon = 179.8,
    center = xyz(0, lon)
  const [right] = camera({ lat: 0, lon, turn: 0, tilt: 65 })
  for (const depth of [0, 350, 700]) {
    const at = (km) => deep(xyz(0, lon - 360 + km / (R * rad)), depth)
    assert.ok(dot(at(50), right) > 0)
    assert.ok(inside(at(radius - 1), center))
    assert.ok(!inside(at(radius + 1), center))
    assert.ok(!inside(at(Math.PI * R), center))
  }
})

test('a sampled layer has outward normals at its top and bottom after mapping depth inward', () => {
  const { values, position, nx, ny, nz } = densityGrid([], 0, 0, 179.9, 80, 20)
  for (let k = 0; k < nz; k++) {
    const depth = position(0, 0, k)[2]
    values.fill(180 - Math.abs(depth - 300), k * nx * ny, (k + 1) * nx * ny)
  }
  const { positions, triangles } = isoSurface(values, nx, ny, nz, 0)
  const { points, normal } = geometry(positions, triangles, position)
  const depths = new Set()
  for (let i = 0; i < points.length; i += 3) {
    const p = points.subarray(i, i + 3),
      n = normal.subarray(i, i + 3)
    const depth = (1 - Math.hypot(...p)) * R
    const top = depth < 300
    near(depth, top ? 120 : 480, 0.001)
    near(Math.hypot(...n), 1, 1e-6)
    assert.ok(dot(p, n) * (top ? 1 : -1) > 0.9)
    depths.add(Math.round(depth))
  }
  assert.deepEqual(depths, new Set([120, 480]))
})

test('deterministic samples reproduce both Gaussian spreads and the residual about a curved sheet', () => {
  const p = {
    origin: [0, 180, 340],
    axes: [
      [0, -1, 0],
      [0, 0, 1],
      [-1, 0, 0],
    ],
    weight: 0.02,
    spread: [18, 9],
    sigma: 3,
    coef: [2, -0.03, 0.04, 0.002, -0.0004, 0.001],
  }
  const samples = cloud([p])
  assert.deepEqual(samples, cloud([p]))
  assert.ok(samples.length > 0)
  assert.equal(cloud([{ ...p, weight: p.weight * 2 }]).length, 2 * samples.length)
  assert.equal(
    cloud([
      { ...p, origin: [0, 180, 850] },
      { ...p, origin: [0, 180, -150] },
    ]).length,
    0,
  )
  const o = ecef(p.origin)
  const means = [0, 0, 0],
    seconds = [0, 0, 0]
  for (let i = 0; i < samples.length; i += 3) {
    // Undo the spherical display projection, then recover local distances in
    // the ellipsoidal coordinate system used to fit the mixture.
    const [x, y, z] = samples.subarray(i, i + 3)
    const lat = Math.atan2(z, Math.hypot(x, y)) / rad,
      lon = Math.atan2(y, x) / rad
    const delta = ecef([lat, lon, (1 - Math.hypot(x, y, z)) * R]).map((x, k) => x - o[k])
    const [u, v, w] = p.axes.map((axis) => dot(delta, axis))
    const standard = [u / p.spread[0], v / p.spread[1], (w - height(p, u, v)) / p.sigma]
    standard.forEach((t, k) => {
      means[k] += t / (samples.length / 3)
      seconds[k] += (t * t) / (samples.length / 3)
    })
  }
  for (const mean of means) near(mean, 0, 0.02)
  for (const second of seconds) near(second, 1, 0.02)
})
