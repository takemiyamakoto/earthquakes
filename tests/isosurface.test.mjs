import assert from 'node:assert/strict'
import test from 'node:test'
import { isoSurface } from '../src/isosurface.ts'

function sample([nx, ny, nz], field, level = 0) {
  const values = new Float32Array(nx * ny * nz)
  let i = 0
  for (let z = 0; z < nz; z++) for (let y = 0; y < ny; y++) for (let x = 0; x < nx; x++) values[i++] = field(x, y, z)
  const { positions, triangles } = isoSurface(values, nx, ny, nz, level)
  assert.ok(positions instanceof Float32Array && triangles instanceof Uint32Array)
  const points = Array.from({ length: positions.length / 3 }, (_, j) => [...positions.subarray(3 * j, 3 * j + 3)])
  const faces = Array.from({ length: triangles.length / 3 }, (_, j) => [...triangles.subarray(3 * j, 3 * j + 3)])
  return { points, faces }
}

function normal([a, b, c]) {
  const [x, y, z] = b.map((n, i) => n - a[i])
  const [u, v, w] = c.map((n, i) => n - a[i])
  return [y * w - z * v, z * u - x * w, x * v - y * u]
}

test('planes interpolate in grid units, reach the data boundary and face toward lower values', () => {
  const size = [3, 4, 5]
  for (const axis of [0, 1, 2]) {
    for (const sign of [-1, 1]) {
      const { points, faces } = sample(size, (...p) => sign * p[axis], sign * 1.25)
      for (const p of points) assert.equal(p[axis], 1.25)
      let area = 0
      for (const face of faces) {
        const n = normal(face.map((i) => points[i]))
        assert.ok(sign * n[axis] < 0)
        area += Math.abs(n[axis]) / 2
      }
      const [a, b] = size.filter((_, i) => i !== axis)
      assert.equal(area, (a - 1) * (b - 1))
      assert.equal(points.length, (a + 1) * (b + 1))
    }
  }
})

test('a sphere inside the volume has a shared, closed mesh with outward normals', () => {
  const center = [9, 10, 11],
    radius = 7.5
  const offset = (p) => p.map((x, i) => x - center[i])
  const { points, faces } = sample([19, 21, 23], (...p) => radius - Math.hypot(...offset(p)))
  assert.ok(points.length > 500)
  for (const p of points) assert.ok(Math.abs(Math.hypot(...offset(p)) - radius) < 0.1)
  const edges = new Map()
  for (const face of faces) {
    const n = normal(face.map((i) => points[i]))
    const v = offset(points[face[0]])
    assert.ok(n[0] * v[0] + n[1] * v[1] + n[2] * v[2] > 0)
    face.forEach((a, i) => {
      const b = face[(i + 1) % 3]
      const key = [Math.min(a, b), Math.max(a, b)].join(',')
      edges.set(key, (edges.get(key) ?? 0) + 1)
    })
  }
  for (const count of edges.values()) assert.equal(count, 2)
  assert.equal(points.length - edges.size + faces.length, 2)
})

test('missing samples break the surface and constant data produces no shell', () => {
  const size = [7, 3, 4]
  const { points, faces } = sample(size, (x, y) => (x === 3 ? NaN : 1 - y))
  assert.ok(faces.length)
  assert.ok(points.every(([x, y]) => (x < 2 || x > 4) && y === 1))
  for (const face of faces) {
    const xs = face.map((i) => points[i][0])
    assert.ok(Math.max(...xs) < 2 || Math.min(...xs) > 4)
  }
  for (const value of [0, 1, -1, NaN]) {
    assert.deepEqual(
      sample(size, () => value),
      { points: [], faces: [] },
    )
  }
})
