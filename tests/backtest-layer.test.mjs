import assert from 'node:assert/strict'
import test from 'node:test'
import { backtestColors, backtestLayer, drawOutcomes } from '../src/backtest-layer.ts'
import { Cells } from '../src/outlook.ts'

// Record paths in the same units as the orthographic projection.
function recorder() {
  let path
  const fills = []
  return {
    fills,
    save() {},
    restore() {},
    beginPath() {
      path = []
    },
    moveTo(x, y) {
      path.push([[x, y]])
    },
    lineTo(x, y) {
      path.at(-1).push([x, y])
    },
    arc(x, y, radius) {
      path.at(-1).push({ x, y, radius })
    },
    closePath() {},
    stroke() {},
    fill() {
      fills.push({ path, color: this.fillStyle, opacity: this.globalAlpha })
    },
  }
}

test('the mask classifies by epicenter alone and includes selected cells without events', () => {
  const cells = new Cells(60)
  const selected = new Uint8Array(cells.n)
  selected[cells.index(1, -179.5)] = 1
  selected[cells.index(-30, 175)] = 1
  const events = [
    { lat: 1, lon: 180.5, depth: 20 },
    { lat: 1, lon: -179.5, depth: 600 },
    { lat: 1, lon: 179.5, depth: 20 },
  ]
  const { outcomes, overlay } = backtestLayer(cells, selected, events)
  assert.deepEqual(
    events.map((event) => outcomes.get(event)),
    [true, true, false],
  )
  const ctx = recorder()
  overlay({ ctx, X: (p) => p[1], Y: (p) => p[2], front: (p) => p[0] < 0 })
  assert.equal(ctx.fills[0].path.length, 2)
  assert.equal(ctx.fills[0].color, backtestColors.area)
  assert.ok(ctx.fills[0].opacity > 0 && ctx.fills[0].opacity < 1)
  assert.ok(ctx.fills[0].path.flat().every(([x]) => Math.abs(x) < 0.2))
  assert.throws(() => backtestLayer(cells, selected.slice(1), []), RangeError)
  selected[0] = 2
  assert.throws(() => backtestLayer(cells, selected, []), RangeError)
})

test('cutaway clipping keeps the visible portion of a boundary cell and skips the far side', () => {
  const cells = new Cells(320)
  const selected = new Uint8Array(cells.n)
  selected[cells.index(0, 8.5)] = selected[cells.index(0, -172)] = 1
  const { overlay } = backtestLayer(cells, selected, [])
  const rim = Math.cos(950 / 6371)
  const ctx = recorder()
  overlay({ ctx, X: (p) => p[1], Y: (p) => p[2], front: (p) => p[0] > rim })
  const { path } = ctx.fills[0]
  assert.equal(path.length, 1)
  const radii = path[0].map(([x, y]) => Math.hypot(x, y))
  const edge = Math.sin(950 / 6371)
  assert.ok(Math.max(...radii) <= edge && Math.max(...radii) > edge - 1e-5)
  assert.ok(Math.min(...radii) < edge - 1e-4)
})

test('miss diamonds appear on top of hit circles even with coincident epicenters', () => {
  const ctx = recorder()
  drawOutcomes(
    ctx,
    [false, true].map((hit) => ({ x: 10, y: 20, mag: 5, hit })),
    1,
  )
  const [circle, diamond] = ctx.fills
  assert.equal(circle.color, backtestColors.hit)
  assert.ok(circle.path[0][1].radius > 0)
  assert.equal(diamond.color, backtestColors.miss)
  assert.equal(diamond.path[0].length, 4)
  assert.deepEqual(
    diamond.path[0].map(([x, y]) => [Math.sign(x - 10), Math.sign(y - 20)]),
    [
      [0, -1],
      [1, 0],
      [0, 1],
      [-1, 0],
    ],
  )
})
