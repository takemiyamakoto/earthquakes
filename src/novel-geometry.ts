// The quadrature and derivatives below mirror the locked response-geometry.ts.
// Keep the patch incidence matrix so that quiet destinations can move too.
import { dot, R, rad, xyz, type XYZ } from './catalog.ts'
import type { Cells } from './outlook.ts'
import { ecef, geodetic, height } from './patches.ts'
import type { Component, Fit } from './subsurface.ts'

const nodes = [0, Math.sqrt(3), -Math.sqrt(3)]
// Common denominator 6 cancels on renormalizing each supported patch.
const weight = (x: number) => (x === 0 ? 4 : 1)

// The WGS84 radii of curvature convert normal motion at depth to motion
// on the unit sphere used by Cells.near. East and north stay local even
// at the date line. Lengths, including the catalogue depth, are in km.
function tangent(normal: XYZ, lat: number, lon: number, depth: number) {
  const eccentricitySquared = 6.69437999014e-3
  const q = 1 - eccentricitySquared * Math.sin(lat * rad) ** 2
  const prime = 6378.137 / Math.sqrt(q)
  const meridian = (prime * (1 - eccentricitySquared)) / q
  const east = (R * dot(normal, xyz(0, lon + 90))) / (prime - depth)
  const north = (R * dot(normal, xyz(lat + 90, lon))) / (meridian - depth)
  return { east, north }
}

function integrate(cells: Cells, p: Component) {
  // Each row stores unnormalized mass, two depth moments and six derivatives.
  const rows = new Map<number, Float64Array>()
  const [a, b, normal] = p.axes
  const origin = ecef(p.origin)
  const width = Math.max(40, 0.48 * cells.km)
  const unit = Math.min(25, p.sigma, ...p.spread)
  const samples: number[] = []
  let retained = 0
  for (const x of nodes)
    for (const y of nodes) {
      const u = x * p.spread[0],
        v = y * p.spread[1]
      const phi = [1, x, y, (x * x - 1) / Math.SQRT2, x * y, (y * y - 1) / Math.SQRT2]
      for (const z of nodes) {
        const h = height(p, u, v) + p.sigma * z
        const at = (k: number) => origin[k] + u * a[k] + v * b[k] + h * normal[k]
        const [lat, lon, depth] = geodetic([at(0), at(1), at(2)])
        if (depth < 0 || depth > 700) continue
        const { east, north } = tangent(normal, lat, lon, depth)
        samples.length = 0
        let mass = 0,
          gradient = 0
        cells.near(lat, lon, 3.5 * width, (i, dx, dy, r) => {
          const w = Math.exp(-0.5 * (r / width) ** 2)
          const d = (unit * (dx * east + dy * north)) / (width * width)
          samples.push(i, w, d)
          mass += w
          gradient += w * d
        })
        if (!mass) continue
        const node = weight(x) * weight(y) * weight(z)
        retained += node
        for (let k = 0; k < samples.length; k += 3) {
          const i = samples[k]
          const w = (node * samples[k + 1]) / mass
          // Subtract the derivative of this node's spatial normalizer.
          const d = w * (samples[k + 2] - gradient / mass)
          let row = rows.get(i)
          if (!row) rows.set(i, (row = new Float64Array(9)))
          row[0] += w
          row[1] += w * depth
          row[2] += w * depth * depth
          for (let m = 0; m < 6; m++) row[3 + m] += d * phi[m]
        }
      }
    }
  return { rows, retained }
}

// Gradients of projected log density with respect to the six coefficients
// of every contributing sheet. The uniform component damps sparse cells.
export function field(cells: Cells, fit: Fit) {
  const n = fit.patches.length
  const offsets = new Uint32Array(n + 1)
  const mass = new Float64Array(cells.n)
  const depth = mass.slice(), second = mass.slice()
  const ids: number[] = [], weights: number[] = [], jac: number[] = []
  for (const [j, p] of fit.patches.entries()) {
    const { rows, retained } = integrate(cells, p)
    if (retained && p.weight > 0) {
      for (const [i, row] of rows) {
        const w = row[0] * p.weight / retained
        if (w < 1e-13) continue
        mass[i] += w
        depth[i] += row[1] * p.weight / retained
        second[i] += row[2] * p.weight / retained
        ids.push(i)
        weights.push(w)
        for (let k = 3; k < 9; k++) jac.push(row[k] / row[0])
      }
    }
    offsets[j + 1] = ids.length
  }
  for (let i = 0; i < cells.n; i++) {
    if (mass[i] === 0) continue
    depth[i] /= mass[i]
    second[i] = Math.sqrt(Math.max(0, second[i] / mass[i] - depth[i] ** 2))
  }
  const index = Uint32Array.from(ids)
  const J = Float64Array.from(jac)
  for (let l = 0; l < index.length; l++) {
    const share = weights[l] / (mass[index[l]] + 1 / cells.n)
    for (let k = 6 * l; k < 6 * l + 6; k++) J[k] *= share
  }
  // Each direction is J^T times a past residual. Saturate each patch to
  // prevent a single well sampled structure dominating a global update.
  function direction(residual: Float64Array) {
    const theta = new Float64Array(6 * n)
    const projected = new Float64Array(3 * cells.n)
    for (let j = 0; j < n; j++) {
      const a = 6 * j
      for (let l = offsets[j]; l < offsets[j + 1]; l++) {
        const y = residual[index[l]]
        for (let k = 0; k < 6; k++) theta[a + k] += y * J[6 * l + k]
      }
      let norm = 0.0025
      for (let k = 0; k < 6; k++) norm += theta[a + k] ** 2
      const scale = 1 / Math.sqrt(norm)
      for (let k = 0; k < 6; k++) theta[a + k] *= scale
      for (let l = offsets[j]; l < offsets[j + 1]; l++) {
        const b = 6 * l, i = 3 * index[l]
        projected[i] += J[b] * theta[a]
        projected[i + 1] += J[b + 1] * theta[a + 1] + J[b + 2] * theta[a + 2]
        projected[i + 2] += J[b + 3] * theta[a + 3] + J[b + 4] * theta[a + 4] + J[b + 5] * theta[a + 5]
      }
    }
    return { theta, projected }
  }
  return { direction, mass, depth, scatter: second }
}

export type Direction = ReturnType<ReturnType<typeof field>['direction']>
// Scale columns for the affine learner. The inverse mapping below is
// shared by the displayed fit and the score derivative.
export const scale = 6
export function displacement(directions: Direction[], weights: number[]) {
  const theta = new Float64Array(directions[0].theta.length)
  for (const [j, d] of directions.entries()) {
    for (let k = 0; k < theta.length; k++) {
      const m = k % 6
      theta[k] += d.theta[k] * scale * weights[3 * j + (m === 0 ? 0 : m < 3 ? 1 : 2)]
    }
  }
  return { theta, rates: new Float64Array(theta.length / 6) }
}
