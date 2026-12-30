// Derivative of the projected *depth-weighted* mass of each quadratic.
// Unlike the archived unweighted projection, a vertical shift can change
// the forecast even for a horizontal sheet. Depth here is from the fit.
import { dot, R, xyz } from './catalog.ts'
import { ecef, geodetic, height } from './patches.ts'
import type { Cells } from './outlook.ts'
import type { Component, Fit } from './subsurface.ts'
import { type Direction, scale } from './novel-geometry.ts'

const nodes = [0, Math.sqrt(3), -Math.sqrt(3)]
const weight = (x: number) => (x === 0 ? 4 : 1)
const clamp = (x: number) => Math.max(-3, Math.min(3, x))

// h is a smooth feature, not a calibrated probability. Include the
// contribution of sampled depth to its derivative along the patch normal.
function integrate(cells: Cells, p: Component) {
  const rows = new Map<number, Float64Array>()
  const [a, b, n] = p.axes,
    o = ecef(p.origin)
  const unit = Math.min(25, p.sigma, ...p.spread)
  const width = Math.max(40, 0.48 * cells.km)
  let total = 0
  const buffer: number[] = []
  for (const x of nodes)
    for (const y of nodes) {
      const u = x * p.spread[0],
        v = y * p.spread[1]
      const phi = [1, x, y, (x * x - 1) / Math.SQRT2, x * y, (y * y - 1) / Math.SQRT2]
      for (const z of nodes) {
        const h = height(p, u, v) + p.sigma * z
        const at = (k: number) => o[k] + u * a[k] + v * b[k] + h * n[k]
        const [lat, lon, depth] = geodetic([at(0), at(1), at(2)])
        if (depth < 0 || depth > 700) continue
        const vertical = xyz(lat, lon)
        const e2 = 0.00669437999014,
          q = 1 - e2 * vertical[2] ** 2
        const prime = 6378.137 / Math.sqrt(q)
        const east = (R * dot(n, xyz(0, lon + 90))) / (prime - depth)
        const north = (R * dot(n, xyz(lat + 90, lon))) / ((prime * (1 - e2)) / q - depth)
        const s = 1 / (1 + Math.exp((28 - depth) / 8))
        const mark = 0.12 + 0.88 * s
        const dz = -unit * dot(n, vertical)
        const dm = (0.88 * s * (1 - s) * dz) / 8
        let mass = 0,
          grad = 0
        buffer.length = 0
        cells.near(lat, lon, 3.5 * width, (i, dx, dy, r) => {
          const w = Math.exp(-0.5 * (r / width) ** 2)
          const g = (unit * (dx * east + dy * north)) / (width * width)
          buffer.push(i, w, g)
          mass += w
          grad += w * g
        })
        if (!mass) continue
        const node = weight(x) * weight(y) * weight(z)
        total += node
        for (let l = 0; l < buffer.length; l += 3) {
          const i = buffer[l],
            w = (node * buffer[l + 1]) / mass
          let row = rows.get(i)
          if (!row) rows.set(i, (row = new Float64Array(8)))
          row[0] += w
          row[1] += w * mark
          const d = w * (dm + mark * (buffer[l + 2] - grad / mass))
          for (let k = 0; k < 6; k++) row[k + 2] += d * phi[k]
        }
      }
    }
  return { rows, total }
}

export function contrast(cells: Cells, fit: Fit) {
  const m = fit.patches.length,
    n = cells.n
  const offset = new Int32Array(m + 1)
  const mass = new Float64Array(n),
    marked = mass.slice()
  const ids: number[] = [],
    jac: number[] = []
  for (const [j, p] of fit.patches.entries()) {
    const { rows, total } = integrate(cells, p)
    if (total > 0 && p.weight > 0)
      for (const [i, r] of rows) {
        const w = p.weight / total
        if (w * r[0] < 1e-13) continue
        mass[i] += w * r[0]
        marked[i] += w * r[1]
        ids.push(i)
        for (let k = 0; k < 6; k++) jac.push(w * r[k + 2])
      }
    offset[j + 1] = ids.length
  }
  const J = Float64Array.from(jac),
    index = Int32Array.from(ids)
  for (let l = 0; l < index.length; l++)
    for (let k = 6 * l; k < 6 * l + 6; k++) J[k] /= marked[index[l]] + 0.5 / n
  function project(theta: Float64Array<ArrayBuffer>): Direction {
    if (theta.length !== 6 * m) throw Error('Mismatched patch count')
    const projected = new Float64Array(3 * n)
    for (let j = 0; j < m; j++) {
      const a = 6 * j
      for (let l = offset[j]; l < offset[j + 1]; l++) {
        const b = 6 * l,
          i = 3 * index[l]
        projected[i] += J[b] * theta[a]
        projected[i + 1] += J[b + 1] * theta[a + 1] + J[b + 2] * theta[a + 2]
        projected[i + 2] += J[b + 3] * theta[a + 3] + J[b + 4] * theta[a + 4] + J[b + 5] * theta[a + 5]
      }
    }
    return { theta, projected }
  }
  function direction(error: Float64Array) {
    const theta = new Float64Array(6 * m)
    for (let j = 0; j < m; j++) {
      const a = 6 * j
      for (let l = offset[j]; l < offset[j + 1]; l++)
        for (let k = 0; k < 6; k++) theta[a + k] += J[6 * l + k] * error[index[l]]
      let norm = 0.0025
      for (let k = 0; k < 6; k++) norm += theta[a + k] ** 2
      for (let k = 0; k < 6; k++) theta[a + k] /= Math.sqrt(norm)
    }
    return project(theta)
  }
  return { mass, marked, project, direction }
}

export function calibration(cells: Cells, fit: Fit, prior: Float32Array, background: Float64Array) {
  const n = cells.n,
    grid = contrast(cells, fit)
  if (prior.length !== 10 * n || background.length !== n || !prior.every(Number.isFinite))
    throw Error('Invalid reporting history')
  const sum = background.reduce((a, b) => a + b, 0)
  const historical = [8, 9].map((k) => {
    let total = 0
    for (let i = 0; i < n; i++) total += prior[10 * i + k]
    const err = Float64Array.from(background, (p, i) => {
      const expected = (total * p) / sum
      return clamp((prior[10 * i + k] - expected) / Math.sqrt(2 + expected))
    })
    return grid.direction(err)
  })
  const x = Float64Array.from(prior)
  for (let i = 0; i < n; i++) {
    x[10 * i + 8] = Math.log((grid.marked[i] + 0.5 / n) / (0.5 * grid.mass[i] + 0.5 / n))
    x[10 * i + 9] = grid.mass[i] / (grid.mass[i] + 1 / n)
  }
  function period(rolling: Float64Array<ArrayBuffer>[]) {
    if (rolling.length !== 2) throw Error('Expected both rolling directions')
    return [...historical, ...rolling.map(grid.project)]
  }
  function features(i: number, p: number, cols: Direction[], row: Float64Array) {
    for (let j = 0; j < 10; j++) row[j] = x[10 * i + j]
    row[10] = clamp(Math.log(n * p) / 3)
    row[11] = clamp(Math.log((p * sum) / background[i]) / 3)
    for (let j = 0; j < 4; j++) {
      const c = cols[j].projected
      for (let k = 0; k < 3; k++) row[12 + 3 * j + k] = scale * c[3 * i + k]
    }
  }
  return { period, features }
}

export type CleanRule = { level: number[]; shape: number[] }
export type Basis = ReturnType<typeof calibration>
export function scoreMap(basis: Basis, dirs: Direction[], p: Float64Array, rule: CleanRule, freeze = false) {
  const x = new Float64Array(24),
    q = new Float64Array(p.length)
  const b = Float64Array.from(freeze ? rule.level : [...rule.level, ...rule.shape])
  let total = 0
  for (let i = 0; i < p.length; i++) {
    if (!p[i]) continue
    basis.features(i, p[i], dirs, x)
    let v = 0
    for (let j = 0; j < b.length; j++) v += x[j] * b[j]
    total += q[i] = p[i] * Math.exp(Math.max(-5, Math.min(5, v)))
  }
  if (!(total > 0 && Number.isFinite(total))) throw Error('No eligible cells')
  for (let i = 0; i < q.length; i++) q[i] /= total
  return q
}
