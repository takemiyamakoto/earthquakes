import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { R, rad, xyz } from '../src/catalog.ts'
import { slabDepths, slabName } from '../src/slab-query.ts'

// A square straddling 180°, with a shared diagonal and optional overlaps.
function square(...surfaces) {
  const vertices = [],
    indices = []
  for (const [slab, depth] of surfaces) {
    const i = vertices.length
    for (const [lat, lon] of [
      [-1, 179],
      [-1, -179],
      [1, -179],
      [1, 179],
    ])
      vertices.push({ slab, depth, point: xyz(lat, lon).map((v) => v * (1 - depth / R)) })
    indices.push(i, i + 1, i + 2, i, i + 2, i + 3)
  }
  return { vertices, triangles: Uint32Array.from(indices), contours: [] }
}

test('radial depth follows the rendered triangle, with one hit on a shared edge or vertex', () => {
  const mesh = square(['ker', 200])
  for (const lon of [-180, 180]) {
    const hits = slabDepths(mesh, 0, lon)
    assert.equal(hits.length, 1)
    assert.ok(Math.abs(hits[0].depth - (R - (R - 200) * Math.cos(rad) ** 2)) < 1e-8)
  }
  const hits = slabDepths(mesh, -1, 179)
  assert.equal(hits.length, 1)
  assert.ok(Math.abs(hits[0].depth - 200) < 1e-8)
})

test('overlapping surfaces remain distinct, sorted from shallow to deep', () => {
  const mesh = square(['a', 300], ['b', 100], ['a', 200])
  const hits = slabDepths(mesh, 0.4, 179.8)
  assert.deepEqual(
    hits.map((h) => h.slab),
    ['b', 'a', 'a'],
  )
  // This square is a plane of constant x, and its corners lie above the interior.
  const x = xyz(0.4, 179.8)[0]
  for (const [i, z] of [100, 200, 300].entries()) {
    const expected = R + ((R - z) * Math.cos(rad) ** 2) / x
    assert.ok(Math.abs(hits[i].depth - expected) < 1e-8)
  }
})

test('a dipping triangle is intersected at its actual depth below the epicenter', () => {
  const mesh = square(['ker', 35])
  const deep = mesh.vertices[1]
  deep.depth = 250
  deep.point = xyz(-1, -179).map((v) => v * (1 - deep.depth / R))
  const [a, b, c] = mesh.vertices
  const center = a.point.map((v, i) => (v + b.point[i] + c.point[i]) / 3)
  const radius = Math.hypot(...center)
  const lat = Math.asin(center[2] / radius) / rad
  const lon = Math.atan2(center[1], center[0]) / rad
  const hits = slabDepths(mesh, lat, lon)
  assert.equal(hits.length, 1)
  assert.ok(Math.abs(hits[0].depth - R * (1 - radius)) < 1e-8)
})

test('a gap, the opposite side of Earth and positions beyond the model have no depth', () => {
  const mesh = square(['a', 100])
  mesh.triangles = mesh.triangles.slice(0, 3)
  assert.equal(slabDepths(mesh, -0.4, -179.8).length, 1)
  assert.deepEqual(slabDepths(mesh, 0.4, 179.8), [])
  assert.deepEqual(slabDepths(mesh, 0, 0), [])
  assert.deepEqual(slabDepths(mesh, -2, 180), [])
})

test('every bundled Slab2 region has a name', () => {
  const { slabs } = JSON.parse(readFileSync(new URL('../public/data/slab2.json', import.meta.url)))
  for (const code of Object.keys(slabs)) assert.notEqual(slabName(code), code)
  assert.equal(slabName('ker'), 'Kermadec')
})
