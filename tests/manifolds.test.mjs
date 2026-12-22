import assert from 'node:assert/strict'
import test from 'node:test'
import { R, rad, xyz } from '../src/catalog.ts'
import {
  crossings,
  curvature,
  depth,
  featuresAt,
  gradient,
  supported,
  supportXY,
} from '../src/manifolds.ts'

const flat = [100, 0, 0, 0, 0, 0]
const sheet = (coef, center = [0, 0], spread = [100, 80, 0]) => ({ coef, center, spread })
const group = (sheets, center = [0, 0]) => ({ center, point: xyz(...center), surface: { sheets } })
const close = (a, b, tolerance = 1e-8) => assert.ok(Math.abs(a - b) < tolerance, a + ' != ' + b)

test('quadratic chart uses east, north, and signed cross terms in km before clipping', () => {
  const coef = [100, 2, -3, 0.5, -0.25, -0.125]
  assert.equal(depth(coef, 4, -8), 140)
  assert.deepEqual(gradient(coef, 4, -8), [8, -2])
  assert.equal(depth(coef, 0, 100), -1450)
  assert.equal(depth(coef, 100, 0), 5300)
})

test('absolute principal curvature detects saddles and accounts for slope', () => {
  assert.equal(curvature([100, 10, 5, 0, 0, 0], 30, 50), 0)
  // The two principal curvatures at the origin are +0.02 and -0.02 per km.
  close(curvature([100, 0, 0, 0.01, 0, -0.01], 0, 0), 0.02)
  close(curvature([100, 0, 0, 0, 0.02, 0], 0, 0), 0.02)
  // A parabolic cylinder has one nonzero curvature z'' / (1 + z'²)^(3/2).
  close(curvature([100, 0, 0, -0.01, 0, 0], 50, 0), 0.02 / 2 ** 1.5)
})

test('support respects rotation, both RMS radii and the 0–700 km depth interval', () => {
  const s = sheet(flat, [11, 27], [75, 25, Math.PI / 2])
  const [x, y] = supportXY(s, 1, 0)
  close(x, 11)
  close(y, 177)
  assert.equal(supported(s, x, y), true)
  assert.equal(supported(s, x, y + 0.1), false)
  assert.equal(supported(s, 61, 27), true)
  assert.equal(supported(s, 62, 27), false)
  assert.equal(supported(sheet(flat, [0, 0], [10, 0, 0]), 0, 0), false)
  for (const z of [-1, 0, 700, 701]) {
    assert.equal(supported(sheet([z, 0, 0, 0, 0, 0]), 0, 0), z === 0 || z === 700)
  }
})

test('a bowl and a plane meet along a closed ring at their common depth', () => {
  // 95 + 0.002(x² + y²) = 100 exactly at radius 50 km.
  const bowl = sheet([95, 0, 0, 0.002, 0, 0.002], [10, -4], [80, 65, 0.5])
  const segments = crossings(group([sheet(flat), bowl]))
  let length = 0
  for (const [a, b] of segments) {
    for (const [x, y, z] of [a, b]) {
      close(Math.hypot(x, y), 50)
      close(z, 100)
      close(depth(bowl.coef, x, y), z)
    }
    length += Math.hypot(a[0] - b[0], a[1] - b[1])
  }
  close(length, Math.PI * 100, 0.2)
})

test('intersection traces end where either sheet runs out of support', () => {
  const a = sheet(flat, [0, 50], [80, 50, 0])
  const b = sheet([100, 0.5, 0, 0, 0, 0], [0, -50], [90, 55, 0])
  const ends = crossings(group([a, b])).flat()
  const ys = ends.map(([, y]) => y)
  close(Math.min(...ys), -50, 3)
  close(Math.max(...ys), 60, 3)
  for (const [x, y, z] of ends) {
    close(x, 0)
    close(z, 100)
    assert.ok(y >= -50 - 1e-8 && y <= 60 + 1e-8)
  }
})

test('a shared depth requires overlap, valid depths and a transverse crossing', () => {
  const slope = (degrees, z = 100) => [z, Math.tan(degrees * rad), 0, 0, 0, 0]
  const a = sheet(flat)
  assert.deepEqual(crossings(group([a])), [])
  assert.deepEqual(crossings(group([a, a])), [])
  assert.deepEqual(crossings(group([a, sheet(slope(4))])), [])
  assert.ok(crossings(group([a, sheet(slope(6))])).length > 0)
  assert.deepEqual(crossings(group([a, sheet(slope(25), [0, 500])])), [])
  for (const z of [-10, 710]) {
    const invalid = sheet([z, 0, 0, 0, 0, 0])
    assert.deepEqual(crossings(group([invalid, sheet(slope(25, z))])), [])
  }
})

test('an intersection cannot extend above the surface or below the depth limit', () => {
  // Both sheets meet at x = 0 with z = 350 + 5y, valid only from y = -70 to +70 km.
  const pair = [-1, 1].map((slope) => sheet([350, slope, 5, 0, 0, 0]))
  const ends = crossings(group(pair)).flat()
  const depths = ends.map(([, , z]) => z)
  close(Math.min(...depths), 0, 18)
  close(Math.max(...depths), 700, 18)
  for (const [x, y, z] of ends) {
    close(x, 0)
    close(z, 350 + 5 * y)
    assert.ok(z >= 0 && z <= 700)
  }
})

test('field distance follows the shortest route across the antimeridian', () => {
  // Intersection along the 179.8 E meridian, passing through the equator.
  const center = [0, 179.8]
  const line = group([sheet(flat), sheet([100, 0.5, 0, 0, 0, 0])], center)
  const level = [line]
  const across = featuresAt(level, xyz(0, -179.8))
  assert.equal(across.support, true)
  assert.equal(across.curvature, 0)
  close(across.distance, 0.4 * rad * R, 0.001)
  close(featuresAt(level, xyz(...center)).distance, 0, 0.001)
  const far = featuresAt(level, xyz(0, 170))
  assert.equal(far.support, false)
  close(far.distance, 9.8 * rad * R, 0.001)
})

test('field picks the strongest overlapping bend and reports absent traces', () => {
  const weak = group([sheet([100, 0, 0, 0.001, 0, 0])])
  const strong = group([sheet([100, 0, 0, 0, 0.01, 0])])
  const level = [weak, strong]
  const here = featuresAt(level, xyz(0, 0))
  assert.equal(here.support, true)
  close(here.curvature, 0.01)
  assert.equal(here.distance, Infinity)
  assert.deepEqual(featuresAt(level, xyz(0, 10)), { support: false, curvature: 0, distance: Infinity })
})
