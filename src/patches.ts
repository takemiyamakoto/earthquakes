// Curved patches as fitted by research/patches, evaluated in the browser.
// A patch is a quadratic height field over its own tilted plane, so it can
// describe a vertical fault as easily as a level surface.
import { clamp, rad, type Pair, type XYZ } from './catalog.ts'

export interface Patch {
  /** Latitude, longitude and depth of the local origin. */
  origin: XYZ
  /** Earth-centered unit vectors: two along the sheet, one across it. */
  axes: [XYZ, XYZ, XYZ]
  /** Height in km: c0 + c1 u + c2 v + c3 u² + c4 uv + c5 v². */
  coef: [number, number, number, number, number, number]
  spread: Pair
  sigma: number
  n: number
}
export interface Sheet extends Patch {
  weight: number
  center: XYZ
  dip: number
  azimuth: number
  curvature: Pair
  /** Thin and well supported enough to read as a surface. */
  sheet: boolean
  /** A matching sheet appears in separate fits to 1990-2014 and 2015-2023. */
  replicated: boolean
  slab: { name: string; offset: number; angle: number; share: number } | null
  mechanisms: { n: number; angle: number } | null
}
export interface Seam {
  patches: Pair
  angle: number
  km: number
  earlier: number
  later: number
  path: [XYZ, XYZ][]
}

const A = 6378.137
const E2 = 6.69437999014e-3
export function ecef([lat, lon, depth]: XYZ): XYZ {
  const s = Math.sin(lat * rad),
    c = Math.cos(lat * rad)
  const n = A / Math.sqrt(1 - E2 * s * s)
  return [
    (n - depth) * c * Math.cos(lon * rad),
    (n - depth) * c * Math.sin(lon * rad),
    (n * (1 - E2) - depth) * s,
  ]
}
export function geodetic([x, y, z]: XYZ): XYZ {
  const p = Math.hypot(x, y)
  let lat = Math.atan2(z, p * (1 - E2)),
    h = 0
  for (let i = 0; i < 8; i++) {
    const s = Math.sin(lat),
      c = Math.cos(lat)
    const n = A / Math.sqrt(1 - E2 * s * s)
    // Divide by whichever of cos or sin is larger, so the poles are safe.
    h = c > 0.5 ? p / c - n : z / s - n * (1 - E2)
    lat = Math.atan2(z, p * (1 - (E2 * n) / (n + h)))
  }
  return [lat / rad, Math.atan2(y, x) / rad, -h]
}

export function height({ coef: [a, b, c, d, e, f] }: Patch, u: number, v: number) {
  return a + b * u + c * v + d * u * u + e * u * v + f * v * v
}
/** Point on the sheet at u, v km from its origin, as latitude, longitude, depth. */
export function surface(p: Patch, u: number, v: number): XYZ {
  const o = ecef(p.origin),
    w = height(p, u, v)
  const at = (i: number) => o[i] + u * p.axes[0][i] + v * p.axes[1][i] + w * p.axes[2][i]
  return geodetic([at(0), at(1), at(2)])
}
/** Largest absolute principal curvature, per km. */
export function bend({ coef: [, b, c, d, e, f] }: Patch, u: number, v: number) {
  const p = b + 2 * d * u + e * v,
    q = c + e * u + 2 * f * v
  const g = 1 + p * p + q * q
  const mean = ((1 + q * q) * d - p * q * e + (1 + p * p) * f) / g ** 1.5
  const gauss = (4 * d * f - e * e) / (g * g)
  return Math.abs(mean) + Math.sqrt(Math.max(0, mean * mean - gauss))
}
/**
 * Standard error of the fitted height, in km, from the scatter about the sheet
 * and the number of events. Assumes normal scatter and a Gaussian footprint, so
 * it grows quickly beyond one spread. It omits errors in which events belong.
 */
export function uncertainty({ sigma, n, spread }: Patch, u: number, v: number) {
  const s = u / spread[0],
    t = v / spread[1]
  const leverage =
    1 + s * s + t * t + (s * s - 1) ** 2 / 2 + s * s * t * t + (t * t - 1) ** 2 / 2
  return sigma * Math.sqrt(leverage / Math.max(n, 6))
}
/** Dip from horizontal in degrees at u, v. */
export function dip(p: Patch, u: number, v: number) {
  const [, b, c, d, e, f] = p.coef
  const g: XYZ = [-(b + 2 * d * u + e * v), -(c + e * u + 2 * f * v), 1]
  const n = [0, 1, 2].map((i) => g[0] * p.axes[0][i] + g[1] * p.axes[1][i] + g[2] * p.axes[2][i])
  const [lat, lon] = surface(p, u, v)
  const up = [
    Math.cos(lat * rad) * Math.cos(lon * rad),
    Math.cos(lat * rad) * Math.sin(lon * rad),
    Math.sin(lat * rad),
  ]
  const cos = Math.abs(n[0] * up[0] + n[1] * up[1] + n[2] * up[2]) / Math.hypot(...n)
  return Math.acos(clamp(cos, 0, 1)) / rad
}
export const reach = 2
