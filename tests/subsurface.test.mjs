import assert from 'node:assert/strict'
import test from 'node:test'
import { dot, R, rad, xyz } from '../src/catalog.ts'
import { densityGrid } from '../src/density.ts'
import { ground, onEarth } from '../src/ellipsoid.ts'
import { isoSurface } from '../src/isosurface.ts'
import { ecef, height } from '../src/patches.ts'
import { camera, centerOn, cloud, coverage, detailAt, geometry, pan, radius, underPointer, zoomOffset } from '../src/subsurface.ts'

const near = (a, b, tolerance = 1e-8) => assert.ok(Math.abs(a - b) < tolerance, `${a} != ${b}`)
const deep = (p, depth) => p.map((x) => x * (1 - depth / R))
/** Where a place appears from the map center, right and down in Earth radii. */
const seen = (point, view, depth = 0) => {
  const [right, up] = camera(view)
  const center = onEarth(xyz(view.lat, view.lon), depth)
  const away = onEarth(point, depth).map((x, i) => x - center[i])
  return [dot(away, right), -dot(away, up)]
}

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
    near((dot(onEarth(p), up) - dot(onEarth(p, 630), up)) * R, 630 * Math.sin(tilt * rad))
  }
})

test('the globe tilts continuously from an overhead view to full detail', () => {
  assert.equal(detailAt(1), 0)
  assert.equal(detailAt(2.6), 0)
  assert.equal(detailAt(6), 1)
  assert.equal(detailAt(14), 1)
  for (let z = 2.6; z < 6; z += 0.01) {
    const change = detailAt(z + 0.01) - detailAt(z)
    assert.ok(change >= 0 && change < 0.006)
  }
})

test('dragging follows the same screen directions after both tilt and turn', () => {
  for (const angles of [{ tilt: 0, turn: 0 }, { tilt: 65, turn: -28 }, { tilt: 76, turn: 145 }]) {
    const [right, up] = camera({ lat: 0, lon: 0, ...angles })
    const { east, north } = pan(24, -17, angles)
    // At 0°, 0° east and north are the positive y and z directions.
    near(dot([0, -east, -north], right), 24)
    near(dot([0, -east, -north], up), 17)
  }
})

test('an off-center zoom follows the same location through tilt and across the date line', () => {
  const start = { lat: -20, lon: 175, tilt: 0, turn: 0 }
  const point = underPointer(0.24, 0.13, 0, camera(start))
  let center = start
  for (const zoom of [1.5, 2.5, 3.8, 4.5, 5.9, 8, 4, 2, 1]) {
    const detail = detailAt(zoom)
    const view = { ...center, tilt: detail * 65, turn: -28 * detail }
    const depth = detail * 350
    const r = zoom * (1 - depth / R)
    center = centerOn(point, 0.24 / r, 0.13 / r, view, depth)
    if (zoom > 4) assert.ok(center.lon < -160)
    const [, , eye] = camera({ ...view, ...center })
    const [x, y] = seen(point, { ...view, ...center }, depth)
    near(x * zoom, 0.24)
    near(y * zoom, 0.13)
    assert.ok(dot(point, eye) > 0)
  }
  near(center.lat, start.lat)
  near(center.lon, start.lon)
})

test('a centered zoom stays put and the inverse camera recovers an offset on the tilted globe', () => {
  const point = xyz(51, 160)
  const view = { lon: 160, tilt: 65, turn: -28 }
  const still = centerOn(point, 0, 0, view)
  near(still.lat, 51)
  near(still.lon, 160)
  for (const depth of [0, 350]) {
    const next = centerOn(point, 0.04, -0.02, view, depth)
    const k = 1 - depth / R
    const [x, y] = seen(point, { ...view, ...next }, depth)
    near(x, 0.04 * k)
    near(y, -0.02 * k)
    const back = underPointer(0.04, -0.02, view.tilt, camera({ ...view, ...next }), depth)
    // At depth this is good to a few meters.
    back.forEach((v, i) => near(v, point[i], depth ? 1e-6 : 1e-9))
  }
})

test('zooming over Tonga, Japan or Kamchatka brings the pointed location into the full detail area', () => {
  const start = { lat: 12, lon: 145, tilt: 0, turn: 0 }
  for (const point of [xyz(-20.5, -178.2), xyz(38, 141), xyz(54.45, 161.69)]) {
    const [dx, dy] = seen(point, start)
    let lon = start.lon
    for (const zoom of [1, 2, 3, 4, 5, 6, 8, 14, 6, 4, 2, 1]) {
      const detail = detailAt(zoom)
      const tilt = 65 * detail
      const r = zoom * (1 - detail * 350 / R)
      const { x, y } = zoomOffset(dx / r, dy / r, tilt, detail)
      const center = centerOn(point, x, y, { lon, tilt, turn: -28 * detail }, detail * 350)
      if (zoom >= 6) assert.equal(coverage(dot(point, xyz(center.lat, center.lon))), 1)
      if (zoom === 1) {
        near(center.lat, start.lat)
        near(center.lon, start.lon)
      }
      lon = center.lon
    }
  }
})

test('zoom falls back to the center over empty sky or beyond a reachable polar latitude', () => {
  const view = { lat: 0, lon: 0, tilt: 0, turn: 0 }
  assert.equal(underPointer(0.9, 0.7, 0, camera(view)), undefined)
  assert.equal(centerOn(xyz(20, 0), 1.1, 0, view), undefined)
  assert.equal(centerOn(xyz(89, 0), 0.2, 0, view), undefined)
  assert.equal(centerOn(xyz(85, 0), 0, 0.5, view), undefined)
})

test('local detail fades across the date line without hiding the surrounding globe', () => {
  const lon = 179.8,
    center = xyz(0, lon)
  const [right, , eye] = camera({ lat: 0, lon, turn: 0, tilt: 65 })
  for (const depth of [0, 350, 700]) {
    const at = (km) => deep(xyz(0, lon - 360 + km / (R * rad)), depth)
    assert.ok(dot(at(50), right) > 0)
    const opacity = (p) => coverage(dot(p, center) / Math.hypot(...p))
    assert.equal(opacity(at(500)), 1)
    assert.ok(opacity(at(800)) > 0 && opacity(at(800)) < 1)
    assert.equal(opacity(at(radius + 1)), 0)
    assert.ok(dot(at(radius + 1), eye) > 0)
    assert.ok(dot(at(Math.PI * R), eye) < 0)
  }
})

test('a sampled layer has outward normals at its top and bottom after mapping depth inward', () => {
  const { values, position, nx, ny, nz } = densityGrid([], 0, 0, 179.9, 80, 20)
  for (let k = 0; k < nz; k++) {
    const depth = position(0, 0, k)[2]
    values.fill(180 - Math.abs(depth - 300), k * nx * ny, (k + 1) * nx * ny)
  }
  const { positions, triangles } = isoSurface(values, nx, ny, nz, 0)
  const { points, depth: below, normal } = geometry(positions, triangles, position)
  const depths = new Set()
  for (let i = 0; i < points.length; i += 3) {
    const p = points.subarray(i, i + 3),
      n = normal.subarray(i, i + 3)
    const { up, depth } = ground(p)
    const top = depth * R < 300
    near(below[i / 3], top ? 120 : 480, 0.001)
    near(depth * R, top ? 120 : 480, 0.002)
    near(Math.hypot(...n), 1, 1e-6)
    assert.ok(dot(up, n) * (top ? 1 : -1) > 0.95)
    depths.add(Math.round(depth * R))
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
    // The globe has the shape that the mixture was fitted in, so local
    // distances come straight from the drawn positions.
    const delta = Array.from(samples.subarray(i, i + 3), (x, k) => x * R - o[k])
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
