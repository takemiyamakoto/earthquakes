import assert from 'node:assert/strict'
import test from 'node:test'
import { dot, R, rad, xyz } from '../src/catalog.ts'
import { densityGrid } from '../src/density.ts'
import { ground, onEarth } from '../src/ellipsoid.ts'
import { isoSurface } from '../src/isosurface.ts'
import { ecef, height } from '../src/patches.ts'
import { camera, carry, centerOn, cloud, coverage, detailAt, geometry, inward, maxZoom, pan, radius, underPointer } from '../src/subsurface.ts'

const near = (a, b, tolerance = 1e-8) => assert.ok(Math.abs(a - b) < tolerance, `${a} != ${b}`)
const deep = (p, depth) => p.map((x) => x * (1 - depth / R))
/** Where a place appears from the view's aim, right and down in Earth radii. */
const seen = (point, view, depth = 0) => {
  const [right, up] = camera(view)
  const center = onEarth(xyz(view.lat, view.lon), view.depth ?? 0)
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
  const start = { lat: -20, lon: 175, depth: 350, tilt: 0, turn: 0 }
  const point = underPointer(0.24, 0.13, camera(start), start)
  let center = start
  for (const zoom of [1.5, 2.5, 3.8, 4.5, 5.9, 8, 4, 2, 1]) {
    const detail = detailAt(zoom)
    const view = { ...center, tilt: detail * 65, turn: -28 * detail }
    const depth = detail * 350
    center = { ...view, ...centerOn(point, depth, 0.24 / zoom, 0.13 / zoom, view) }
    if (zoom > 4) assert.ok(center.lon < -160)
    const [x, y] = seen(point, center, depth)
    near(x * zoom, 0.24)
    near(y * zoom, 0.13)
    assert.ok(dot(point, camera(center)[2]) > 0)
  }
  near(center.lat, start.lat)
  near(center.lon, start.lon)
})

test('any visible point can be held at any depth while the view is aimed at another', () => {
  let checked = 0
  for (const [lat, lon] of [[-20.5, -178.2], [54, 161], [0, 180], [71, -8], [-60, -26]])
    for (const tilt of [0, 30, 65, 86])
      for (const turn of [-150, -28, 90])
        for (const depth of [0, 350, 700]) {
          const view = { lat, lon, depth, tilt, turn }
          const axes = camera(view)
          for (const [dx, dy] of [[0, 0], [0.05, -0.02], [-0.08, 0.06]])
            for (const layer of [0, 120, 640]) {
              // Start from a view that has moved, as it does during a gesture.
              const point = underPointer(dx, dy, axes, view, layer)
              if (!point) continue
              const [x, y] = seen(point, view, layer)
              near(x, dx, 1e-5)
              near(y, dy, 1e-5)
              const next = centerOn(point, layer, dx, dy, { ...view, turn: turn + 3 })
              if (!next) continue
              const [u, v] = seen(point, { ...view, ...next, turn: turn + 3 }, layer)
              near(u, dx, 1e-6)
              near(v, dy, 1e-6)
              checked++
            }
        }
  assert.ok(checked > 1200, `only ${checked} views could be solved`)
})

test('the inverse camera recovers an offset on the tilted globe, and a centered zoom stays put', () => {
  const point = xyz(51, 160)
  for (const depth of [0, 350]) {
    const view = { lat: 51, lon: 160, depth, tilt: 65, turn: -28 }
    const still = centerOn(point, depth, 0, 0, view)
    near(still.lat, 51)
    near(still.lon, 160)
    const next = { ...view, ...centerOn(point, depth, 0.04, -0.02, view) }
    const [x, y] = seen(point, next, depth)
    near(x, 0.04)
    near(y, -0.02)
    const back = underPointer(0.04, -0.02, camera(next), next, depth)
    // At depth this is good to a few meters.
    back.forEach((v, i) => near(v, point[i], depth ? 1e-6 : 1e-9))
  }
})

test('zooming in 3D keeps what is under the pointer there and brings the aim to its depth', () => {
  // Each wheel event used to pick a place nearer the middle than the pointer,
  // so what the reader pointed at slid away toward the edge.
  for (const [px, py] of [[150, 0], [300, 0], [300, -120], [-250, 150]])
    for (const depth of [40, 350, 610]) {
      const base = 330
      let zoom = 6
      let view = { lat: -20.5, lon: -178.2, depth: 350, tilt: 65, turn: -28 }
      const point = underPointer(px / (base * zoom), py / (base * zoom), camera(view), view, depth)
      if (!point) continue
      const away = () => Math.hypot(...onEarth(point, depth).map((v, i) => v - onEarth(xyz(view.lat, view.lon), view.depth)[i]))
      const before = away()
      while (zoom < maxZoom) {
        const next = Math.min(maxZoom, zoom * 1.05)
        view.depth = depth + ((view.depth - depth) * zoom) / next
        zoom = next
        view = { ...view, ...centerOn(point, depth, px / (base * zoom), py / (base * zoom), view) }
      }
      const [x, y] = seen(point, view, depth)
      near(x * base * zoom, px, 1e-4)
      near(y * base * zoom, py, 1e-4)
      near(view.depth, depth + ((350 - depth) * 6) / maxZoom, 1e-6)
      // The view turns about its aim. The nearer that is, the less it swings.
      assert.ok(away() < (1.25 * before * 6) / maxZoom, `${away() * R} km from the aim, ${before * R} before`)
    }
})

test('zooming over Tonga, Japan or Kamchatka brings the pointed location into the full detail area', () => {
  const start = { lat: 12, lon: 145, depth: 350, tilt: 0, turn: 0 }
  for (const point of [xyz(-20.5, -178.2), xyz(38, 141), xyz(54.45, 161.69)]) {
    const [dx, dy] = seen(point, start)
    let lon = start.lon
    for (const zoom of [1, 2, 3, 4, 5, 6, 8, 14, maxZoom, 14, 6, 4, 2, 1]) {
      const detail = detailAt(zoom)
      const tilt = 65 * detail
      const share = inward(dx / zoom, dy / zoom, tilt, detail)
      assert.ok(share > 0 && share <= 1)
      const view = { lon, depth: 350, tilt, turn: -28 * detail }
      const center = centerOn(point, detail * 350, (dx / zoom) * share, (dy / zoom) * share, view)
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
  const view = { lat: 0, lon: 0, depth: 0, tilt: 0, turn: 0 }
  assert.equal(underPointer(0.9, 0.7, camera(view), view), undefined)
  assert.equal(centerOn(xyz(20, 0), 0, 1.1, 0, view), undefined)
  assert.equal(centerOn(xyz(89, 0), 0, 0.2, 0, view), undefined)
  assert.equal(centerOn(xyz(85, 0), 0, 0, 0.5, view), undefined)
})

test('moving up the page goes deeper, stops at either end of the column and never races', () => {
  const r = 330 * 10
  // From overhead the page is flat ground, so the depth stays as it was.
  assert.deepEqual(carry(50, { tilt: 0, depth: 350, r }), { depth: 350, y: 50 })
  const down = carry(-50, { tilt: 65, depth: 350, r })
  near(down.depth, 350 + (50 / r) * R * Math.sin(65 * rad))
  near(down.y, -50)
  for (const tilt of [0, 30, 65, 76, 86]) for (const depth of [0, 350, 700]) for (const dy of [-400, -20, 20, 400]) {
    const next = carry(dy, { tilt, depth, r })
    assert.ok(next.depth >= 0 && next.depth <= 700)
    assert.ok(next.y * dy >= 0 && Math.abs(next.y) <= Math.abs(dy) + 1e-9)
    // Whatever depth doesn't cover comes from the ground.
    const ground = (next.y + ((next.depth - depth) / R) * r * Math.sin(tilt * rad)) / Math.cos(tilt * rad)
    assert.ok(Math.abs(ground) <= 4.2 * Math.abs(dy), `${ground} for ${dy} at ${tilt}°`)
  }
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
