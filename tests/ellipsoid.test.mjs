import assert from 'node:assert/strict'
import test from 'node:test'
import { dot, R, rad, xyz } from '../src/catalog.ts'
import { equatorial, facing, ground, onEarth, outline, polar, rho, screen } from '../src/ellipsoid.ts'
import { ecef, geodetic } from '../src/patches.ts'
import { camera } from '../src/subsurface.ts'

const near = (a, b, tolerance = 1e-9) => assert.ok(Math.abs(a - b) < tolerance, `${a} != ${b}`)
const places = [-90, -56.2, -45, -20.5, 0, 12, 38, 52.6, 89.9, 90].flatMap((lat) => [-180, -93, 0, 141, 179.9].map((lon) => [lat, lon]))
const views = [
  { lat: 0, lon: 0, tilt: 0, turn: 0 },
  { lat: 12, lon: 145, tilt: 0, turn: 0 },
  { lat: 45, lon: -120, tilt: 0, turn: 0 },
  { lat: -20.5, lon: -178.2, tilt: 65, turn: -28 },
  { lat: 54, lon: 161, tilt: 76, turn: 145 },
  { lat: 90, lon: 0, tilt: 0, turn: 0 },
  { lat: -89, lon: 30, tilt: 40, turn: 80 },
]

test('Earth is 21 km wider at the equator than at the poles', () => {
  near(Math.hypot(...onEarth(xyz(0, 77))) * R, equatorial, 1e-6)
  near(Math.hypot(...onEarth(xyz(90, 0))) * R, polar, 1e-6)
  near(equatorial - polar, 21.385, 1e-3)
  // WGS84 defines the flattening as 1 / 298.257223563.
  near(equatorial / (equatorial - polar), 298.257223563, 1e-6)
})

test('hypocenters are drawn where the fits place them', () => {
  for (const [lat, lon] of places)
    for (const depth of [0, 33, 350, 700]) {
      const truth = ecef([lat, lon, depth])
      onEarth(xyz(lat, lon), depth).forEach((x, i) => near(x * R, truth[i], 1e-6))
      // Slabs keep depth in the length of the vector instead.
      onEarth(xyz(lat, lon).map((x) => x * (1 - depth / R))).forEach((x, i) => near(x * R, truth[i], 1e-6))
    }
})

test('a position leads back to its latitude and depth within a few meters', () => {
  for (const [lat, lon] of places)
    for (const depth of [0, 33, 350, 700]) {
      const at = onEarth(xyz(lat, lon), depth)
      const { up, depth: below } = ground(at)
      near(below * R, depth, 1e-3)
      up.forEach((x, i) => near(x * R, xyz(lat, lon)[i] * R, 5e-3))
      const [a, , c] = geodetic(at.map((x) => x * R))
      near(Math.asin(up[2]) / rad, a, 1e-5)
      near(below * R, c, 1e-3)
    }
})

test('the outline encloses every place and passes through those on the horizon', () => {
  for (const view of views) {
    const axes = camera(view)
    const [right, up, eye] = axes
    const { long, short, angle } = outline(axes)
    let most = 0
    for (let lat = -90; lat <= 90; lat += 3)
      for (let lon = -180; lon < 180; lon += 3) {
        const q = onEarth(xyz(lat, lon))
        most = Math.max(most, rho(dot(q, right), dot(q, up), axes))
      }
    assert.ok(most <= 1 + 1e-12 && most > 0.998, String(most))
    for (let t = 0; t < 360; t += 7) {
      // Up is square to the line of sight all along the edge.
      const q = onEarth(right.map((x, i) => x * Math.cos(t * rad) + up[i] * Math.sin(t * rad)))
      const [x, y] = [dot(q, right), dot(q, up)]
      near(rho(x, y, axes), 1)
      const along = x * Math.cos(angle) + y * Math.sin(angle),
        across = y * Math.cos(angle) - x * Math.sin(angle)
      near((along / short) ** 2 + (across / long) ** 2, 1)
    }
    near(long * R, equatorial, 1e-6)
    near(short * R, Math.hypot(equatorial * eye[2], polar * Math.sqrt(1 - eye[2] ** 2)), 1e-6)
  }
  // From above the equator the whole difference shows, and from a pole none.
  near(outline(camera(views[0])).short * R, polar, 1e-6)
  near(outline(camera(views[5])).short * R, equatorial, 1e-6)
})

test('the place under a pixel is the one drawn there, and only the near side counts', () => {
  const v = { x: 640, y: 410, r: 465 }
  for (const view of views) {
    const axes = camera(view)
    let seen = 0
    for (const [lat, lon] of places) {
      const p = xyz(lat, lon)
      for (const depth of [0, 350]) {
        const { x, y, z } = screen(v, axes, p, depth)
        if (z < 0.05) continue
        const found = facing((x - v.x) / v.r, (v.y - y) / v.r, axes, depth / R)
        found.forEach((c, i) => near(c, p[i], depth ? 1e-5 : 1e-9))
        seen++
      }
    }
    assert.ok(seen > 10)
    const { long } = outline(axes)
    assert.equal(facing(long * 1.0001, 0, axes) && facing(0, long * 1.0001, axes), undefined)
  }
})

test('straight down follows the vertical, which misses the center of Earth', () => {
  const p = xyz(45, 0)
  const [top, bottom] = [onEarth(p), onEarth(p, 700)]
  const down = top.map((x, i) => (x - bottom[i]) * R)
  near(Math.hypot(...down), 700, 1e-6)
  down.forEach((x, i) => near(x / 700, p[i]))
  // On the way to the center it would end 2.3 km to the side.
  const length = Math.hypot(...top)
  const aside = down.map((x, i) => x - (700 * top[i]) / length)
  near(Math.hypot(...aside), 2.35, 0.01)
})
