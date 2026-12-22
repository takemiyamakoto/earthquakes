import assert from 'node:assert/strict'
import test from 'node:test'
import { bend, dip, ecef, geodetic, surface, uncertainty } from '../src/patches.ts'

const near = (a, b, e = 1e-6) => assert(Math.abs(a - b) < e, `${a} is not ${b}`)
// Local east, north, up at a site.
function enu(lat, lon) {
  const r = Math.PI / 180
  const [sa, ca, so, co] = [Math.sin(lat * r), Math.cos(lat * r), Math.sin(lon * r), Math.cos(lon * r)]
  return [[-so, co, 0], [-sa * co, -sa * so, ca], [ca * co, ca * so, sa]]
}
const patch = (lat, lon, axes, coef) => ({ origin: [lat, lon, 50], axes, coef, spread: [80, 40], sigma: 5, n: 100 })

test('geodetic conversion round trips near poles, the dateline and at depth', () => {
  for (const p of [[-20, 179.99, 600], [89.9, 10, 5], [-89.99, -120, 30], [0, -180, 0], [45, 90, 300]]) {
    const q = geodetic(ecef(p))
    near(q[0], p[0])
    near(Math.cos(((q[1] - p[1]) * Math.PI) / 180), 1)
    near(q[2], p[2])
  }
})

test('a level patch dips zero and a wall dips ninety degrees', () => {
  const [e, n, u] = enu(-20, 178)
  near(dip(patch(-20, 178, [e, n, u], [0, 0, 0, 0, 0, 0]), 0, 0), 0, 1e-4)
  near(dip(patch(-20, 178, [n, u, e], [0, 0, 0, 0, 0, 0]), 0, 0), 90, 1e-4)
  // One km up for one km east is 45 degrees.
  near(dip(patch(-20, 178, [e, n, u], [0, 1, 0, 0, 0, 0]), 0, 0), 45, 1e-4)
})

test('surface points follow the height field in kilometres', () => {
  const p = patch(10, 20, enu(10, 20), [2, 0, 0, 0.001, 0, 0])
  const [lat, lon, depth] = surface(p, 0, 0)
  near(lat, 10)
  near(lon, 20)
  near(depth, 48)
})

test('curvature is exact for a paraboloid and unchanged by its orientation', () => {
  near(bend(patch(0, 0, enu(0, 0), [0, 0, 0, 0.002, 0, 0.001]), 0, 0), 0.004, 1e-12)
  near(bend(patch(0, 0, enu(0, 0), [0, 0, 0, 0.002, 0, -0.003]), 0, 0), 0.006, 1e-12)
})

test('surface uncertainty is lowest inside the footprint and shrinks with data', () => {
  const p = patch(0, 0, enu(0, 0), [0, 0, 0, 0, 0, 0])
  assert(uncertainty(p, 160, 0) > 2 * uncertainty(p, 0, 0))
  near(uncertainty({ ...p, n: 400 }, 30, 10), uncertainty(p, 30, 10) / 2, 1e-12)
})
