import assert from 'node:assert/strict'
import test from 'node:test'
import { backtestLayer, trustColors, trustOverlay } from '../src/backtest-layer.ts'
import { Cells } from '../src/outlook.ts'

function paint(overlay, front) {
  const fills = []
  let path = []
  const ctx = {
    save() {},
    restore() {},
    beginPath() { path = [] },
    moveTo(x, y) { path.push([[x, y]]) },
    lineTo(x, y) { path.at(-1).push([x, y]) },
    closePath() {},
    fill() { fills.push({ path, color: this.fillStyle, opacity: this.globalAlpha }) },
  }
  overlay({ ctx, front, X: (p) => p[1], Y: (p) => p[2] })
  return fills
}

test('geometry weights color only supported cells, including both endpoints and exact thirds', () => {
  const cells = new Cells(60)
  const weights = new Float32Array(cells.n), support = new Uint8Array(cells.n)
  const values = [0, 0.33333, 1 / 3, 0.66666, 2 / 3, 1]
  values.forEach((weight, i) => {
    const cell = cells.index(0, -50 + i * 20)
    support[cell] = 1
    weights[cell] = weight
  })
  // A large weight alone cannot add a cell to the union.
  weights[cells.index(0, 70)] = 1
  const fills = paint(trustOverlay(cells, weights, support), (p) => p[0] > 0)
  assert.deepEqual(fills.map((f) => f.color), [trustColors.history, trustColors.mixed, trustColors.geometry])
  assert.equal(new Set(fills.map((f) => f.color)).size, 3)
  assert.deepEqual(fills.map((f) => f.path.length), [2, 2, 2])
  assert.ok(fills.every((f) => f.opacity > 0 && f.opacity < 1))
  const centers = fills.flatMap((f) => f.path.map((ring) => ring[0][0]))
  assert.deepEqual(centers, centers.toSorted((a, b) => a - b))
  assert.deepEqual(paint(trustOverlay(cells, weights, support.fill(0)), () => true), [])
})

test('trust and forecast shading share globe and cutaway clipping across the date line', () => {
  const cells = new Cells(240)
  const weights = new Float32Array(cells.n).fill(0.55), support = new Uint8Array(cells.n)
  for (const lon of [-179, 179, 171.5, 0]) support[cells.index(0, lon)] = 1
  const trust = trustOverlay(cells, weights, support)
  const { overlay } = backtestLayer(cells, support, [])
  for (const limit of [0, Math.cos(950 / 6371)]) {
    const front = (p) => -p[0] > limit
    const [fill] = paint(trust, front)
    assert.equal(fill.color, trustColors.mixed)
    assert.equal(fill.path.length, 3)
    assert.deepEqual(fill.path, paint(overlay, front)[0].path)
    const max = Math.max(...fill.path.flat().map(([x, y]) => Math.hypot(x, y)))
    if (limit) assert.ok(Math.abs(max - Math.sin(950 / 6371)) < 1e-5)
    else assert.ok(max > Math.sin(950 / 6371))
  }
})

test('trust rejects mismatched grids, nonbinary support and invalid weights even outside support', () => {
  const cells = new Cells(12)
  const weights = new Float32Array(cells.n), support = new Uint8Array(cells.n)
  assert.throws(() => trustOverlay(cells, weights.slice(1), support), RangeError)
  assert.throws(() => trustOverlay(cells, weights, support.slice(1)), RangeError)
  support[1] = 2
  assert.throws(() => trustOverlay(cells, weights, support), RangeError)
  support[1] = 0
  for (const w of [-0.01, 1.01, Infinity, -Infinity, NaN]) {
    weights[1] = w
    assert.throws(() => trustOverlay(cells, weights, support), RangeError)
  }
})
