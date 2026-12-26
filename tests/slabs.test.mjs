import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { dot, R, xyz } from '../src/catalog.ts'
import { slabMesh } from '../src/slabs.ts'

const grid = (slabs) => ({ step: 0.2, unit_km: 0.1, slabs })
const close = (a, b) => assert.ok(Math.abs(a - b) < 1e-8, `${a} != ${b}`)
const atDepth = (point) => (1 - Math.hypot(...point)) * R

test('Slab2 joins adjacent samples across 180° and preserves depth in km', () => {
  const rows = [-2, -1].flatMap((i) => [
    [i, 899, 250],
    [i, -900, 750, 1250],
  ])
  const { vertices, triangles, contours } = slabMesh(grid({ ker: rows }))
  assert.equal(vertices.length, 6)
  assert.equal(triangles.length, 12)
  assert.equal(new Set(triangles).size, 6)
  for (const { depth, point } of vertices) close(atDepth(point), depth)
  const p = vertices[triangles[0]]
  close(dot(p.point, xyz(-0.4, 179.8)), 1 - 25 / R)
  assert.deepEqual(
    contours.map(([, , depth]) => depth),
    [50, 50, 100, 100],
  )
  for (const [a, b, depth] of contours) {
    for (const point of [a, b]) {
      close(atDepth(point), depth)
      assert.ok(point[0] < -0.98)
    }
    assert.notDeepEqual(a, b)
  }
})

test('overlapping slabs stay separate and repeated samples contribute a median within each bin', () => {
  const a = [
    [0, 0, 900, 500],
    [0, 0, 300],
    [0, 0, 500],
    [1, 0, 500, 500],
  ]
  const b = [
    [0, 0, 2000, 2000],
    [1, 0, 2000, 2000],
  ]
  const { vertices, triangles, contours } = slabMesh(grid({ a, b }))
  assert.equal(vertices.length, 8)
  assert.equal(triangles.length, 12)
  assert.equal(contours.length, 0)
  for (const v of vertices) close(v.depth, v.slab === 'a' ? 50 : 200)
  for (let i = 0; i < triangles.length; i += 3) {
    const slab = vertices[triangles[i]].slab
    assert.equal(vertices[triangles[i + 1]].slab, slab)
    assert.equal(vertices[triangles[i + 2]].slab, slab)
  }
})

test('even a coarse block cannot span a missing sample or borrow one from another slab', () => {
  const a = [
    [0, 0, 100, 200, 300],
    [1, 0, 200],
    [1, 2, 400],
    [2, 0, 300, 400, 500],
  ]
  const b = [[1, 1, 300]]
  for (const stride of [1, 2]) {
    const mesh = slabMesh(grid({ a, b }), stride)
    assert.equal(mesh.triangles.length, 0)
    assert.equal(mesh.contours.length, 0)
  }
  const filled = grid({ a: [...a, ...b] })
  assert.equal(slabMesh(filled).triangles.length, 24)
  assert.equal(slabMesh(filled, 2).triangles.length, 6)
})

test('all bundled slabs have outward-facing triangles at rest and during rotation', () => {
  const data = JSON.parse(readFileSync(new URL('../public/data/slab2.json', import.meta.url)))
  for (const stride of [1, 3]) {
    const { vertices, triangles } = slabMesh(data, stride)
    const seen = new Set()
    for (let i = 0; i < triangles.length; i += 3) {
      const a = vertices[triangles[i]],
        b = vertices[triangles[i + 1]],
        c = vertices[triangles[i + 2]]
      seen.add(a.slab)
      assert.equal(a.slab, b.slab)
      assert.equal(a.slab, c.slab)
      const [x, y, z] = b.point,
        [u, v, w] = c.point
      assert.ok(dot(a.point, [y * w - z * v, z * u - x * w, x * v - y * u]) > 0)
    }
    assert.deepEqual(seen, new Set(Object.keys(data.slabs)))
  }
})
