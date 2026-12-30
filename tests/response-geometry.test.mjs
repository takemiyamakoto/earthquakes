import assert from 'node:assert/strict'
import test from 'node:test'
import { updatedFit } from '../src/deform.ts'
import { Cells } from '../src/outlook.ts'
import { projection } from '../src/response-geometry.ts'

const grid = new Cells(119)
const west = grid.index(1.5, 179.9),
  east = grid.index(1.5, -179.9)
const patch = {
  origin: [0, 180, 150],
  axes: [
    [0, 0, 1],
    [-0.8, -0.6, 0],
    [0.6, -0.8, 0],
  ],
  spread: [120, 35],
  sigma: 32,
  coef: [2, 0.12, -0.1, 0.0007, -0.002, 0.002],
  weight: 1,
  n: 100,
}
const fit = { fit: { years: [1973, 2019], events: 100 }, patches: [patch] }
const close = (x, y, tol = 1e-9) => assert.ok(Math.abs(x - y) < tol, `${x} vs ${y}`)
const mass = ({ support: s }) => s / (1 - s) / grid.n

test('projection preserves mass across the date line and returns independent sparse responses', () => {
  const { source } = projection(grid, fit)
  const a = source(east),
    b = source(west)
  close(a.cells.get(east).affinity, a.support)
  close(a.cells.get(west).affinity, b.cells.get(east).affinity)
  close(
    [...a.cells.keys()].reduce((s, k) => s + mass(source(k)), 0),
    1,
  )
  assert.ok(a.depth > 0 && a.depth < 700 && a.scatter > 0 && a.cells.get(east).bend > 0)
  a.cells.clear()
  assert.ok(source(east).cells.size > 0)
  const empty = { support: 0, depth: 0, scatter: 0, steps: [], cells: new Map() }
  assert.deepEqual(source(grid.index(0, 0)), empty)
  assert.deepEqual(
    projection(grid, { ...fit, patches: [{ ...patch, origin: [0, 180, 1000] }] }).source(east),
    empty,
  )
  assert.throws(() => projection(grid, { ...fit, fit: { years: [1973, 2024] } }))
})

test('source displacement and destination response match nonlinear re-projection derivatives', () => {
  const a = projection(grid, fit).source(east)
  const [{ j, theta }] = a.steps
  assert.equal(j, 0)
  const h = 1e-4
  const gradient = [],
    other = []
  for (let k = 0; k < 6; k++) {
    const step = (t) =>
      projection(grid, updatedFit(fit, { rates: new Float64Array(1), theta: new Float64Array(6).with(k, t) }))
    const hi = step(h),
      lo = step(-h)
    const derivative = (i) => Math.log(mass(hi.source(i)) / mass(lo.source(i))) / (2 * h)
    gradient.push(derivative(east))
    other.push(derivative(west))
  }
  const scale = (0.6 * Math.sqrt(a.support)) / Math.hypot(0.2, ...gradient)
  for (let k = 0; k < 6; k++) close(theta[k], scale * gradient[k], 1e-7)
  const pair = a.cells.get(west)
  close(pair.bend, pair.affinity * theta.reduce((s, v, k) => s + v * other[k], 0), 1e-7)
})

test('overlapping patches split support and preserve conditional depth moments', () => {
  const a = projection(grid, fit).source(east)
  const p = { ...patch, weight: 0.5 }
  const b = projection(grid, { ...fit, patches: [p, p] }).source(east)
  for (const key of ['support', 'depth', 'scatter']) close(a[key], b[key])
  close(b.cells.get(west).affinity, a.cells.get(west).affinity)
  close(b.cells.get(west).bend, a.cells.get(west).bend / Math.sqrt(2))
  assert.equal(b.steps.length, 2)
})
