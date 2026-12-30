import assert from 'node:assert/strict'
import { existsSync } from 'node:fs'
import { test } from 'node:test'
import { xyz } from '../src/catalog.ts'
import { calibration, contrast, scoreMap } from '../src/clean-geometry.ts'
import { movement, updatedFit } from '../src/deform.ts'
import { displacement, field, scale } from '../src/novel-geometry.ts'
import { Cells } from '../src/outlook.ts'

const cells = new Cells(140)
const floor = 0.5 / cells.n
const grid = () => new Float64Array(cells.n)
const sum = (xs) => xs.reduce((a, b) => a + b, 0)
const close = (a, b, tol = 1e-10) => assert(Math.abs(a - b) < tol, `${a} vs ${b}`)

// Oblique dip against both longitude and latitude at high latitude.
// At zero dip the normal points down, so positive offsets increase depth.
function patch(depth, dip = 0.45) {
  const lat = 73.2,
    lon = 179.8
  const mix = (a, b, u, v) => a.map((x, i) => u * x + v * b[i])
  const east = xyz(0, lon + 90),
    north = xyz(lat + 90, lon),
    up = xyz(lat, lon)
  const along = mix(north, east, 0.8, -0.6),
    across = mix(east, north, 0.8, 0.6)
  return {
    origin: [lat, lon, depth],
    axes: [
      along,
      mix(across, up, Math.cos(dip), Math.sin(dip)),
      mix(across, up, Math.sin(dip), -Math.cos(dip)),
    ],
    coef: [1, 0.12, -0.06, 0.00025, -0.00045, 0.001],
    spread: [48, 29],
    sigma: 7,
    weight: 1,
    n: 2,
  }
}

// Differentiate the displayed quadratics directly. The depth and kernel
// cutoffs keep the same quadrature nodes over this small interval.
function derivative(fit, theta) {
  const eps = 1e-4
  const step = (sign) =>
    contrast(
      cells,
      updatedFit(fit, {
        theta: theta.map((v) => sign * eps * v),
        rates: new Float64Array(fit.patches.length),
      }),
    ).marked
  const above = step(1),
    below = step(-1)
  return above.map((v, i) => Math.log((v + floor) / (below[i] + floor)) / (2 * eps))
}

test('each depth-weighted offset, tilt and curvature derivative follows the 3D fit across the date line', () => {
  const fit = { patches: [patch(55)] }
  const g = contrast(cells, fit)
  close(sum(g.mass), 1)
  assert(g.mass.some((v, i) => v > 0 && cells.lon[i] < -170))
  assert(g.mass.some((v, i) => v > 0 && cells.lon[i] > 170))
  for (let j = 0; j < 6; j++) {
    const theta = new Float64Array(6)
    theta[j] = 1
    const { projected } = g.project(theta)
    const numerical = derivative(fit, theta)
    const group = j === 0 ? 0 : j < 3 ? 1 : 2
    assert(numerical.some((v) => Math.abs(v) > 0.01))
    for (let i = 0; i < cells.n; i++) {
      if (!g.mass[i] && numerical[i] === 0) continue
      for (let k = 0; k < 3; k++) close(projected[3 * i + k], k === group ? numerical[i] : 0, 1e-6)
    }
  }
})

test('vertical motion changes the depth mark even on a horizontal patch', () => {
  const p = { ...patch(28, 0), coef: Array(6).fill(0), spread: [1, 1], sigma: 1, n: 1 }
  const fit = { patches: [p] }
  const g = contrast(cells, fit)
  const theta = Float64Array.of(1, 0, 0, 0, 0, 0)
  close(movement(p, theta, 0), 1)
  const { projected } = g.project(theta)
  // Near the midpoint of the smooth mark its slope is about 0.88 / 32 per km.
  const slope = g.marked.reduce((s, v, i) => s + (v + floor) * projected[3 * i], 0)
  close(slope, 0.88 / 32, 0.0002)
  const numerical = derivative(fit, theta)
  for (let i = 0; i < cells.n; i++) if (g.mass[i]) close(numerical[i], projected[3 * i], 1e-6)
})

test('depth clipping retains partial patches and ignores unsupported and zero-weight patches', () => {
  const outside = [patch(-100), patch(820), { ...patch(50), weight: 0 }]
  const empty = contrast(cells, { patches: outside })
  assert.deepEqual(empty.mass, grid())
  assert.deepEqual(empty.marked, grid())
  assert(empty.direction(grid().fill(1)).theta.every((v) => v === 0))
  assert.throws(() => empty.project(new Float64Array(6)), /patch count/)
  for (const depth of [2, 698]) {
    const p = { ...patch(depth), weight: 0.25 }
    const fit = { patches: [p, ...outside] }
    const g = contrast(cells, fit)
    close(sum(g.mass), p.weight)
    const original = field(cells, fit)
    assert(g.mass.every((x, i) => Math.abs(x - original.mass[i]) < 1e-14))
    assert(g.marked.every((x, i) => x >= 0.12 * g.mass[i] && x <= g.mass[i]))
    if (depth === 2) assert(sum(g.marked) < 0.5 * p.weight)
    else close(sum(g.marked), p.weight)
  }
})

test('the score and displayed displacement use the same bounded movements for all four proposals', () => {
  const fit = {
    patches: [
      { ...patch(55), weight: 0.7 },
      { ...patch(38, -0.2), weight: 0.3 },
    ],
  }
  const prior = new Float32Array(10 * cells.n)
  const i = cells.index(73.2, 179.8),
    j = cells.index(73.2, -179.8)
  assert.notEqual(i, j)
  prior[10 * i + 8] = 50
  prior[10 * j + 9] = 27
  const base = grid().fill(1 / cells.n)
  const basis = calibration(cells, fit, prior, base)
  const exposure = field(cells, fit)
  const rolling = [i, j].map((cell) => {
    const error = grid()
    error[cell] = 1
    return exposure.direction(error).theta
  })
  const dirs = basis.period(rolling)
  const rule = {
    level: Array(12).fill(0.03),
    shape: [0.03, -0.02, 0.04, -0.05, 0.02, 0.01, 0.02, 0.03, -0.04, -0.01, 0.03, 0.02],
  }
  const step = displacement(dirs, rule.shape)
  const bound =
    scale * dirs.reduce((s, _, d) => s + Math.max(...rule.shape.slice(3 * d, 3 * d + 3).map(Math.abs)), 0)
  assert(bound <= 1.5)
  for (const [k, p] of fit.patches.entries()) {
    const local = (theta) => Math.hypot(...theta.subarray(6 * k, 6 * k + 6))
    assert(dirs.every((d) => local(d.theta) > 0 && local(d.theta) <= 1))
    assert(local(step.theta) <= bound)
    close(movement(p, step.theta, k), Math.min(p.sigma, ...p.spread, 25) * local(step.theta))
  }
  const p = base.slice()
  p[0] = 0
  const moving = scoreMap(basis, dirs, p, rule)
  const frozen = scoreMap(basis, dirs, p, rule, true)
  assert.deepEqual(frozen, scoreMap(basis, dirs, p, { ...rule, shape: Array(12).fill(0) }))
  assert.notDeepEqual(moving, frozen)
  close(sum(moving), 1)
  close(sum(frozen), 1)
  assert.equal(moving[0], 0)
  const numerical = derivative(fit, step.theta)
  // Divide by the odds change in an unsupported cell to cancel both normalizers.
  const reference = moving[1] / frozen[1]
  assert.equal(numerical[1], 0)
  assert(numerical.some((v) => Math.abs(v) > 1e-4))
  for (let k = 1; k < cells.n; k++) close(Math.log(moving[k] / frozen[k] / reference), numerical[k], 1e-6)
})

test(
  'the training bound leaves calibration intact and caps even four aligned proposals',
  {
    skip:
      !existsSync('.cache/footprint/history.csv') &&
      'the training module hashes its historical input on import',
  },
  async () => {
    const { bound } = await import('../scripts/train-clean.mjs')
    const b = Float64Array.from({ length: 24 }, (_, i) => (i < 12 ? 10 : 0))
    assert.deepEqual(bound(b.slice()), b)
    const proposals = []
    for (let j = 0; j < 4; j++) {
      const sign = j % 2 ? -1 : 1
      b[12 + 3 * j + 2] = sign * (j + 1)
      proposals.push({ theta: Float64Array.of(0, 0, 0, 0, sign, 0) })
    }
    const limited = bound(b.slice())
    assert.deepEqual(limited.slice(0, 12), b.slice(0, 12))
    const { theta } = displacement(proposals, limited.slice(12))
    close(movement(patch(55), theta, 0), 1.5 * 7)
    close(movement({ ...patch(55), sigma: 40 }, theta, 0), 1.5 * 25)
  },
)

test('clipping bounds the log adjustment and cannot reactivate excluded cells', () => {
  const fit = { patches: [] }
  const prior = new Float32Array(10 * cells.n)
  prior[0] = 1
  prior[10] = -1
  const base = grid().fill(1 / cells.n)
  const basis = calibration(cells, fit, prior, base)
  const dirs = basis.period([new Float64Array(), new Float64Array()])
  const rule = { level: [100, ...Array(11).fill(0)], shape: Array(12).fill(1) }
  const p = grid()
  p[0] = p[1] = 0.5
  const q = scoreMap(basis, dirs, p, rule)
  close(Math.log(q[0] / q[1]), 10)
  assert(q.subarray(2).every((v) => v === 0))
  assert.throws(() => scoreMap(basis, dirs, grid(), rule), /eligible cells/)
  assert.throws(() => basis.period([]), /rolling/)
  prior[10] = NaN
  assert.throws(() => calibration(cells, fit, prior, base), /reporting history/)
})
