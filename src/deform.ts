// A local model of how a 3D quadratic's epicenter distribution responds to
// normal displacement. Depth only comes from the original Makoto fit.
import { clamp, dot, R, xyz, type XYZ } from './catalog.ts'
import { day } from './feed.ts'
import { firstIssue, replay, type Frame, type Issue, type Seeds } from './learning.ts'
import type { LearningEvent } from './learning-data.ts'
import { spatialKernel } from './learning-geometry.ts'
import type { Cells } from './outlook.ts'
import { ecef, geodetic, height } from './patches.ts'
import type { Component, Fit } from './subsurface.ts'

export const week = 7 * day
const period = (time: number) => Math.floor((time - firstIssue) / week)
const unit = (p: Component) => Math.min(25, p.sigma, ...p.spread)
export interface Geometry {
  rates: Float64Array
  theta: Float64Array
}

// Orthonormal Gaussian basis. The RMS shift in km is unit * ||theta||.
function basis(x: number, y: number) {
  return [1, x, y, (x * x - 1) / Math.SQRT2, x * y, (y * y - 1) / Math.SQRT2]
}
export function movement(p: Component, theta: Float64Array, j: number) {
  return unit(p) * Math.hypot(...theta.subarray(6 * j, 6 * j + 6))
}
export function updatedFit(fit: Fit, { rates, theta }: Geometry, withShape = true): Fit {
  const patches = fit.patches.map((p, j) => {
    const [a, b] = p.spread
    const [c, d, e, f, g, h] = p.coef
    const [t, u, v, x, y, z] = theta.subarray(j * 6, j * 6 + 6)
    const s = withShape ? unit(p) : 0
    const coef: Component['coef'] = [
      c + s * (t - (x + z) / Math.SQRT2),
      d + (s * u) / a,
      e + (s * v) / b,
      f + (s * x) / (Math.SQRT2 * a * a),
      g + (s * y) / (a * b),
      h + (s * z) / (Math.SQRT2 * b * b),
    ]
    return { ...p, coef, weight: p.weight * Math.exp(rates[j]) }
  })
  const mass = patches.reduce((s, p) => s + p.weight, 0)
  const original = fit.patches.reduce((s, p) => s + p.weight, 0)
  if (mass) for (const p of patches) p.weight *= original / mass
  return { ...fit, patches }
}

const nodes = [0, Math.sqrt(3), -Math.sqrt(3)]
const weight = (x: number) => (x === 0 ? 2 / 3 : 1 / 6)

// Project each quadrature node onto the equal-area grid. Differentiate
// the normalized kernel on its original support, including empty cells.
function footprint(cells: Cells, p: Component) {
  const mass = new Map<number, Float64Array>()
  const o = ecef(p.origin),
    [a, b, n] = p.axes
  const bw = Math.max(40, 0.48 * cells.km)
  let total = 0
  for (const x of nodes)
    for (const y of nodes) {
      const u = x * p.spread[0],
        v = y * p.spread[1],
        phi = basis(x, y)
      for (const z of nodes) {
        const h = height(p, u, v) + p.sigma * z
        const point = (s: number) =>
          geodetic(o.map((r, i) => r + u * a[i] + v * b[i] + (h + s) * n[i]) as XYZ)
        const [lat, lon, depth] = point(0)
        if (depth < 0 || depth > 700) continue
        // Differentiate the ellipsoid-to-sphere conversion in Cartesian
        // coordinates so crossing the date line does not change the sign.
        const direction = (s: number) => {
          const [lat, lon] = point(s)
          return xyz(lat, lon)
        }
        const minus = direction(-0.001)
        const delta = direction(0.001).map((r, i) => ((r - minus[i]) * R) / 0.002) as XYZ
        const ne = dot(delta, xyz(0, lon + 90)),
          nn = dot(delta, xyz(lat + 90, lon))
        const samples: number[] = []
        let sum = 0,
          mean = 0
        cells.near(lat, lon, 3.5 * bw, (i, east, north, r) => {
          const w = Math.exp(-0.5 * (r / bw) ** 2)
          const d = ((east * ne + north * nn) * unit(p)) / (bw * bw)
          sum += w
          mean += d * w
          samples.push(i, w, d)
        })
        if (!sum) continue
        const m = weight(x) * weight(y) * weight(z)
        total += m
        for (let k = 0; k < samples.length; k += 3) {
          const i = samples[k],
            w = (m * samples[k + 1]) / sum,
            d = samples[k + 2] - mean / sum
          let row = mass.get(i)
          if (!row) mass.set(i, (row = new Float64Array(7)))
          row[0] += w
          for (let l = 0; l < 6; l++) row[l + 1] += w * d * phi[l]
        }
      }
    }
  for (const row of mass.values()) {
    for (let l = 1; l <= 6; l++) row[l] /= row[0]
    row[0] *= p.weight / total
  }
  return mass
}

// Allocate at most 85% of the background common to both starting maps.
// Sparse arrays are ordered by patch for normalization, by cell for scoring.
function support(cells: Cells, seeds: Seeds, fit: Fit) {
  const n = fit.patches.length
  const offsets = new Uint32Array(n + 1)
  const supply = new Float64Array(cells.n)
  const reverse: number[][] = Array.from({ length: cells.n }, () => [])
  const ids: number[] = [],
    owners: number[] = [],
    values: number[] = [],
    jac: number[] = []
  for (const [j, p] of fit.patches.entries()) {
    for (const [i, row] of footprint(cells, p)) {
      supply[i] += row[0]
      reverse[i].push(ids.length)
      ids.push(i)
      owners.push(j)
      values.push(row[0])
      for (let k = 1; k <= 6; k++) jac.push(row[k])
    }
    offsets[j + 1] = ids.length
  }
  const norm = (a: Float32Array) => a.reduce((x, y) => x + y, 0)
  const s = norm(seeds.stable),
    m = norm(seeds.muted)
  const base = new Float64Array(ids.length),
    sums = new Float64Array(n)
  for (let e = 0; e < ids.length; e++) {
    const i = ids[e]
    const common = Math.min(seeds.stable[i] / s, seeds.muted[i] / m)
    base[e] = (0.85 * common * values[e]) / (supply[i] + 1 / cells.n)
    sums[owners[e]] += base[e]
  }
  return {
    n,
    offsets,
    reverse,
    ids: Uint32Array.from(ids),
    owners: Uint32Array.from(owners),
    base,
    sums,
    total: sums.reduce((a, b) => a + b, 0),
    J: Float64Array.from(jac),
  }
}

type Grid = ReturnType<typeof support>
function project(grid: Grid, { rates, theta }: Geometry) {
  const { n, offsets, reverse, ids, base, sums, total, J } = grid
  const local = new Float64Array(reverse.length),
    flex = local.slice()
  const tilted = new Float64Array(ids.length),
    mean = new Float64Array(n * 6)
  const scale = Float64Array.from(rates, Math.exp)
  const normalizer = scale.reduce((s, x, j) => s + x * sums[j], 0)
  for (let j = 0; j < n; j++) {
    if (!sums[j]) continue
    scale[j] *= total / normalizer
    let sum = 0
    for (let e = offsets[j]; e < offsets[j + 1]; e++) {
      let x = 0
      for (let k = 0; k < 6; k++) x += J[6 * e + k] * theta[6 * j + k]
      tilted[e] = base[e] * Math.exp(x)
      sum += tilted[e]
    }
    // Shape can only move probability within a patch. Both forecasts
    // use the very same rate for the entire patch.
    const factor = sums[j] / sum
    for (let e = offsets[j]; e < offsets[j + 1]; e++) {
      const i = ids[e]
      tilted[e] *= factor
      local[i] += scale[j] * base[e] - base[e]
      flex[i] += scale[j] * tilted[e] - base[e]
      for (let k = 0; k < 6; k++) mean[6 * j + k] += (tilted[e] * J[6 * e + k]) / sums[j]
    }
  }
  return { local, flex, scale, mean, tilted }
}

function corrected(issue: Issue, delta: Float64Array) {
  const background = 1 - issue.shares.fast - issue.shares.slow
  const probability = (i: number) => issue.probability(i) + background * delta[i]
  return {
    time: issue.time,
    shares: issue.shares,
    probability,
    map() {
      const a = new Float64Array(delta.length)
      for (let i = 0; i < a.length; i++) a[i] = probability(i)
      return a
    },
  }
}
function augment(f: Frame, fields: ReturnType<typeof project>) {
  const { learning } = f.issue
  return {
    ...f,
    issue: { ...f.issue, local: corrected(learning, fields.local), flex: corrected(learning, fields.flex) },
  }
}

type EvolvingFrame = ReturnType<typeof augment>
const zero = (n: number): Geometry => ({ rates: new Float64Array(n), theta: new Float64Array(6 * n) })
// Gradients of normalized log probability. Estimate rates from the
// fixed-shape control and shape from the evolving model, before updating.
function accumulate(grid: Grid, fields: ReturnType<typeof project>, f: EvolvingFrame, grad: Geometry) {
  const { reverse, owners, base, sums, total, J } = grid
  if (!total) return
  const { local, flex } = f.issue
  const weight = (1 - local.shares.fast - local.shares.slow) * Math.min(1, 12 / f.cells.length)
  let expected = 0
  for (const i of f.cells) {
    const a = weight / local.probability(i),
      b = weight / flex.probability(i)
    for (const e of reverse[i]) {
      const j = owners[e]
      const rate = a * fields.scale[j] * base[e]
      grad.rates[j] += rate
      expected += rate
      const mass = b * fields.scale[j] * fields.tilted[e]
      for (let k = 0; k < 6; k++) grad.theta[6 * j + k] += mass * (J[6 * e + k] - fields.mean[6 * j + k])
    }
  }
  for (let j = 0; j < grid.n; j++) grad.rates[j] -= (expected * fields.scale[j] * sums[j]) / total
}

function update(state: Geometry, grad: Geometry, rateSquare: Float64Array, shapeSquare: Float64Array) {
  const next = zero(state.rates.length)
  const decay = 1 - 1 / 52
  for (let j = 0; j < state.rates.length; j++) {
    rateSquare[j] += grad.rates[j] ** 2
    next.rates[j] = clamp(
      decay * state.rates[j] + (0.12 * grad.rates[j]) / Math.sqrt(rateSquare[j]),
      -1.2,
      1.2,
    )
    for (let i = 6 * j; i < 6 * j + 6; i++) shapeSquare[j] += grad.theta[i] ** 2
    let norm = 0
    for (let i = 6 * j; i < 6 * j + 6; i++) {
      next.theta[i] = decay * state.theta[i] + (0.25 * grad.theta[i]) / Math.sqrt(shapeSquare[j])
      norm += next.theta[i] ** 2
    }
    if (norm > 0.36) for (let i = 6 * j; i < 6 * j + 6; i++) next.theta[i] *= 0.6 / Math.sqrt(norm)
  }
  return next
}

export function evolvingReplay(
  cells: Cells,
  seeds: Seeds,
  fit: Fit,
  history: LearningEvent[],
  observations: LearningEvent[],
  end: number,
  score?: (f: EvolvingFrame) => void,
) {
  const kernel = spatialKernel(cells, fit)
  const grid = support(cells, seeds, fit)
  const rateSquare = new Float64Array(grid.n).fill(4),
    shapeSquare = new Float64Array(grid.n).fill(0.25)
  const states = [zero(grid.n)]
  let grad = zero(grid.n)
  let index = 0,
    fields = project(grid, states[0])
  function advance(time: number) {
    while (index < period(time)) {
      states.push(update(states[index], grad, rateSquare, shapeSquare))
      grad = zero(grid.n)
      fields = project(grid, states[++index])
    }
  }
  const daily = replay(cells, seeds, kernel, history, observations, end, (f) => {
    advance(f.time)
    const issued = augment(f, fields)
    score?.(issued)
    accumulate(grid, fields, issued, grad)
  })
  advance(end)
  return {
    ...daily,
    geometry(time: number) {
      if (!daily.states.has(time)) throw Error('Unknown issue')
      return states[period(time)]
    },
    frame(time: number) {
      const f = daily.frame(time)
      const t = period(time)
      if (index !== t) fields = project(grid, states[(index = t)])
      return augment(f, fields)
    },
  }
}
