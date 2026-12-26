// The curved components of the 1990–2023 mixture in structures.json.
// Keep every exported weight as fitted. Broad background components were
// not exported, and the "sheet" and "replicated" flags are diagnostics only.
import { dot, rad, R, xyz, type XYZ } from './catalog.ts'
import { ecef, type Sheet } from './patches.ts'

const bottom = 700
const tail = 8

function components(patches: Sheet[], events: number) {
  return patches.map(({ origin, weight, axes, coef, spread: [a, b], sigma }) => ({
    origin: ecef(origin),
    U: axes[0],
    V: axes[1],
    W: axes[2],
    coef,
    a,
    b,
    sigma,
    // Joint Gaussian density in events per million cubic km over the fit.
    peak: (events * 1e6 * weight) / ((2 * Math.PI) ** 1.5 * a * b * sigma),
  }))
}

/** Reject a component for the whole grid only when the box containing
 * its eight-sigma extent in the patch frame cannot reach the sampled
 * region. The WGS84 radii of curvature are all less than 1.01 R. */
function nearby(parts: ReturnType<typeof components>, lat: number, lon: number, radius: number) {
  const at = ecef([lat, lon, bottom / 2])
  const distance = Math.SQRT2 * radius * 1.01 + bottom / 2
  return parts.filter(({ origin, U, V, W, a, b, coef, sigma }) => {
    const v: XYZ = [at[0] - origin[0], at[1] - origin[1], at[2] - origin[2]]
    const x = tail * a,
      y = tail * b
    if (Math.abs(dot(v, U)) > distance + x || Math.abs(dot(v, V)) > distance + y) return false
    // Bound |height| over the rectangle |u| <= x, |v| <= y.
    const [A, B, C, D, E, F] = coef.map(Math.abs)
    const h = A + x * (B + D * x + E * y) + y * (C + F * y)
    return Math.abs(dot(v, W)) <= distance + h + tail * sigma
  })
}

/** WGS84 depth runs along the inward geodetic normal, so u, v and w
 * change linearly with depth. Project each vertical just once per patch. */
function column(
  parts: ReturnType<typeof components>,
  lat: number,
  lon: number,
  values: number[] | Float32Array,
  start: number,
  stride: number,
  nz: number,
  limit: number,
) {
  const at = ecef([lat, lon, bottom / 2])
  const up = xyz(lat, lon)
  const half = (nz - 1) / 2,
    dz = bottom / (nz - 1)
  for (const p of parts) {
    const x = at[0] - p.origin[0],
      y = at[1] - p.origin[1],
      z = at[2] - p.origin[2]
    const u = x * p.U[0] + y * p.U[1] + z * p.U[2]
    const du = -dot(up, p.U) * dz
    if (Math.abs(u) > limit * p.a + half * Math.abs(du)) continue
    const v = x * p.V[0] + y * p.V[1] + z * p.V[2]
    const dv = -dot(up, p.V) * dz
    if (Math.abs(v) > limit * p.b + half * Math.abs(dv)) continue
    const w = x * p.W[0] + y * p.W[1] + z * p.W[2]
    const dw = -dot(up, p.W) * dz
    const [a, b, c, d, e, f] = p.coef
    // Along a vertical the residual w - height is quadratic in k - half.
    // Bound its quadratic term to narrow the remaining depth interval.
    const r0 = w - (a + u * (b + d * u + e * v) + v * (c + f * v))
    const r1 = dw - du * (b + 2 * d * u + e * v) - dv * (c + e * u + 2 * f * v)
    const r2 = -du * (d * du + e * dv) - f * dv * dv
    const width = limit * p.sigma + Math.abs(r2) * half * half
    if (Math.abs(r0) > width + Math.abs(r1) * half) continue
    const center = r1 ? half - r0 / r1 : half
    const span = r1 ? width / Math.abs(r1) : half
    const first = Math.max(0, Math.floor(center - span))
    const last = Math.min(nz - 1, Math.ceil(center + span))
    for (let k = first; k <= last; k++) {
      const t = k - half
      const residual = r0 + t * (r1 + t * r2)
      const q = ((u + t * du) / p.a) ** 2 + ((v + t * dv) / p.b) ** 2 + (residual / p.sigma) ** 2
      if (q <= limit * limit) values[start + k * stride] += p.peak * Math.exp(-0.5 * q)
    }
  }
}

/** One sample per km, including both the surface and 700 km. */
export function profile(patches: Sheet[], events: number, lat: number, lon: number): number[] {
  const values = new Array<number>(bottom + 1).fill(0)
  column(components(patches, events), lat, lon, values, 0, 1, values.length, Infinity)
  return values
}

/** Sample a square spanning ±radius km east and north. The maximum spacing
 * is step km. Samples include the center, edges and the two depth limits. */
export function densityGrid(patches: Sheet[], events: number, lat: number, lon: number, radius: number, step: number) {
  if (!(radius > 0 && step > 0 && Number.isFinite(radius) && Number.isFinite(step)))
    throw new RangeError('Expected a positive grid radius and spacing')
  const half = Math.ceil(radius / step)
  const nx = 2 * half + 1,
    ny = nx,
    nz = Math.ceil(bottom / step) + 1
  const values = new Float32Array(nx * ny * nz)
  const parts = nearby(components(patches, events), lat, lon, radius)
  const center = xyz(lat, lon),
    east = xyz(0, lon + 90),
    north = xyz(lat + 90, lon)
  // Spherical azimuthal equidistant map for display. Densities themselves
  // are always evaluated in the ellipsoidal frame of the training fit.
  function position(i: number, j: number, k: number): XYZ {
    const x = ((i - half) * radius) / half,
      y = ((j - half) * radius) / half
    const length = Math.hypot(x, y),
      depth = (k * bottom) / (nz - 1)
    if (!length) return [lat, lon, depth]
    const c = Math.cos(length / R),
      s = Math.sin(length / R) / length
    const axis = (n: number) => c * center[n] + s * (x * east[n] + y * north[n])
    const a = axis(0),
      b = axis(1)
    return [Math.atan2(axis(2), Math.hypot(a, b)) / rad, Math.atan2(b, a) / rad, depth]
  }
  for (let j = 0; j < ny; j++) {
    for (let i = 0; i < nx; i++) {
      const [a, b] = position(i, j, 0)
      // Beyond eight standard deviations a component contributes at most
      // exp(-32) of its peak. Skip those tails only for the display grid.
      column(parts, a, b, values, i + nx * j, nx * ny, nz, tail)
    }
  }
  return { values, nx, ny, nz, position }
}
