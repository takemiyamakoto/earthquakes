// The same geometry code evaluates candidate cells for the occurrence study,
// constructs the globe overlay and draws the fitted meshes in the browser.
import {
  clamp,
  dot,
  frame,
  R,
  type Feature,
  type Sheet,
  type Coefficients,
  type Pair,
  type XYZ,
} from './catalog.ts'

export const curvatureColors = ['#5c82e8', '#a485fd', '#ef7dac', '#ffb568', '#fff2a0']
export const sheetColors = ['#c5a8ff', '#63cdff']
export const seamColor = '#5cf5c9'
export function depth([z, a, b, c, d, e]: Coefficients, x: number, y: number) {
  return z + a * x + b * y + c * x * x + d * x * y + e * y * y
}

export function gradient([, a, b, c, d, e]: Coefficients, x: number, y: number): Pair {
  return [a + 2 * c * x + d * y, b + d * x + 2 * e * y]
}

// For a graph z(x,y), the principal curvatures are H ± sqrt(H²-K).
// Take the larger magnitude so opposite bends of a saddle cannot cancel.
export function curvature(coef: Coefficients, x: number, y: number) {
  const [p, q] = gradient(coef, x, y)
  const [, , , c, d, e] = coef
  const g = 1 + p * p + q * q
  const H = ((1 + q * q) * c - p * q * d + (1 + p * p) * e) / (g * Math.sqrt(g))
  const K = (4 * c * e - d * d) / (g * g)
  return Math.abs(H) + Math.sqrt(Math.max(0, H * H - K))
}

export function supportXY(sheet: Sheet, u: number, v: number): Pair {
  const [a, b, t] = sheet.spread
  const c = Math.cos(t),
    s = Math.sin(t)
  return [sheet.center[0] + 2 * (a * u * c - b * v * s), sheet.center[1] + 2 * (a * u * s + b * v * c)]
}
export function supported(sheet: Sheet, x: number, y: number) {
  const [a, b, t] = sheet.spread
  if (a < 1e-6 || b < 1e-6) return false
  const c = Math.cos(t),
    s = Math.sin(t)
  const dx = x - sheet.center[0],
    dy = y - sheet.center[1]
  const z = depth(sheet.coef, x, y)
  return z >= 0 && z <= 700 && ((dx * c + dy * s) / a) ** 2 + ((dy * c - dx * s) / b) ** 2 <= 4 + 1e-9
}

// Contour the difference of the unbounded quadratics on a triangulation
// across the smaller footprint. Refine each edge root by bisection, then
// retain transverse intersections within *both* footprints and depth range.
type Segment = [XYZ, XYZ]
const seams = new WeakMap<Feature, Segment[]>()
export function crossings(f: Feature): Segment[] {
  const cached = seams.get(f)
  if (cached) return cached
  const lines: Segment[] = []
  seams.set(f, lines)
  const [a, b] = f.surface.sheets
  if (!b) return lines
  const area = (s: Sheet) => s.spread[0] * s.spread[1]
  const base = area(a) < area(b) ? a : b
  const diff = (x: number, y: number) => depth(a.coef, x, y) - depth(b.coef, x, y)
  const n = 96
  function row(j: number): XYZ[] {
    return Array.from({ length: n + 1 }, (_, i) => {
      const [x, y] = supportXY(base, (2 * i) / n - 1, (2 * j) / n - 1)
      return [x, y, diff(x, y)]
    })
  }
  function root(v: XYZ, w: XYZ): XYZ {
    let lo = 0,
      hi = 1
    const dx = w[0] - v[0],
      dy = w[1] - v[1]
    for (let k = 0; k < 32; k++) {
      const m = (lo + hi) / 2
      if (diff(v[0] + dx * m, v[1] + dy * m) > 0 === v[2] > 0) lo = m
      else hi = m
    }
    const x = v[0] + dx * hi,
      y = v[1] + dy * hi
    return [x, y, depth(a.coef, x, y)]
  }
  function triangle(p: XYZ, q: XYZ, r: XYZ) {
    const u = p[2] > 0,
      v = q[2] > 0,
      w = r[2] > 0
    if (u === v && u === w) return
    // p is the lone vertex on its side of the contour.
    if (u === v) [p, r] = [r, p]
    else if (u === w) [p, q] = [q, p]
    const l = root(p, q),
      h = root(p, r)
    if (Math.hypot(l[0] - h[0], l[1] - h[1]) < 1e-6) return
    for (const [x, y] of [l, h]) {
      if (!supported(a, x, y) || !supported(b, x, y)) return
      const [ax, ay] = gradient(a.coef, x, y),
        [bx, by] = gradient(b.coef, x, y)
      // Nearly parallel fits can coincide over large areas by chance.
      const cos = Math.abs(1 + ax * bx + ay * by) / (Math.hypot(1, ax, ay) * Math.hypot(1, bx, by))
      if (cos > Math.cos((5 * Math.PI) / 180)) return
    }
    lines.push([l, h])
  }
  let prev = row(0)
  for (let j = 1; j <= n; j++) {
    const cur = row(j)
    for (let i = 1; i <= n; i++) {
      triangle(prev[i - 1], prev[i], cur[i])
      triangle(prev[i - 1], cur[i - 1], cur[i])
    }
    prev = cur
  }
  return lines
}

type Field = {
  frames: { node: Feature; project: ReturnType<typeof frame>['project']; minDot: number }[]
  traces: { start: XYZ; delta: XYZ; length2: number }[]
}
const fieldCache = new WeakMap<Feature[], Field>()
function field(level: Feature[]): Field {
  const known = fieldCache.get(level)
  if (known) return known
  const traces: Field['traces'] = []
  const frames = level.map((node) => {
    const { project, unproject } = frame(node)
    const maxRadius = Math.max(
      ...node.surface.sheets.map((s) => Math.hypot(...s.center) + 2 * s.spread[0]),
    )
    for (const [a, b] of crossings(node)) {
      const start = unproject(a[0], a[1]),
        end = unproject(b[0], b[1])
      const delta = end.map((v, i) => v - start[i]) as XYZ
      const length2 = dot(delta, delta)
      if (length2 > 0) traces.push({ start, delta, length2 })
    }
    return { node, project, minDot: Math.cos(Math.min(Math.PI, maxRadius / R)) - 1e-10 }
  })
  const data = { traces, frames }
  fieldCache.set(level, data)
  return data
}

// Use every overlapping sheet, independent of test depths and the routing cut.
// Short 3D chords on the unit sphere also work across the antimeridian.
export function featuresAt(level: Feature[], point: XYZ) {
  const { frames, traces } = field(level)
  let bend = 0,
    support = false,
    nearest = Infinity
  for (const { node, project, minDot } of frames) {
    if (dot(point, node.point) < minDot) continue
    const [x, y] = project(point)
    for (const sheet of node.surface.sheets)
      if (supported(sheet, x, y)) {
        support = true
        bend = Math.max(bend, curvature(sheet.coef, x, y))
      }
  }
  for (const { start, delta, length2 } of traces) {
    const x = point[0] - start[0],
      y = point[1] - start[1],
      z = point[2] - start[2]
    const t = clamp((x * delta[0] + y * delta[1] + z * delta[2]) / length2, 0, 1)
    nearest = Math.min(
      nearest,
      (x - t * delta[0]) ** 2 + (y - t * delta[1]) ** 2 + (z - t * delta[2]) ** 2,
    )
  }
  const distance =
    nearest === Infinity ? Infinity : 2 * R * Math.asin(Math.min(1, Math.sqrt(nearest) / 2))
  return { curvature: bend, distance, support }
}
