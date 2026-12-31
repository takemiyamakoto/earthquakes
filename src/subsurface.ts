// Common camera for terrain, live epicenters, forecasts, historical depths
// and the learned volume. Distances use the same scale at every zoom.
import { R, clamp, dot, rad, wrap, xyz, type XYZ } from './catalog.ts'
import { facing, onEarth } from './ellipsoid.ts'
import { ecef, geodetic, height, type Patch } from './patches.ts'

export interface Angles {
  tilt: number
  turn: number
}
export const radius = 950 // km of high-resolution sampling around the map center
export const rim = Math.cos(radius / R)
const innerAngle = 680 / R
/** Detail is complete inside this angle and fades out by the rim. */
export const innerRim = Math.cos(innerAngle)
/** Fade the contour into the overview before reaching the grid boundary. */
export const coverage = (cosine: number) => clamp((cosine - rim) / (innerRim - rim), 0, 1)

// Leave enough room for the overview flights to live epicenters.
export const overhead = 2.6
export const closeZoom = 3
export const minZoom = 0.75
/** Close enough for the 0–700 km column to fill a large screen. Any closer
 * and the 10 km sampling would show at the edges of thin sheets. */
export const maxZoom = 24
/** The view is aimed at the middle of the 0–700 km column until the reader
 * zooms in on something above or below it. */
export const midDepth = 350
export function detailAt(zoom: number) {
  const t = clamp((zoom - overhead) / 3, 0, 1)
  return t * t * (3 - 2 * t)
}

/** Invert the projected east and north directions at the focus point.
 * A vertical drag spans more ground as we look along the surface. */
export function pan(dx: number, dy: number, { tilt, turn }: Angles) {
  const c = Math.cos(turn * rad),
    s = Math.sin(turn * rad)
  const along = dy / Math.cos(tilt * rad)
  return { east: -c * dx - s * along, north: -s * dx + c * along }
}

/** Move the view's aim up or down the page, staying at the same distance from
 * the reader. On a tilted view that is mostly depth. Past either end of the
 * column only the ground is left to follow, and seen almost edge on it would
 * rush by, so hold it back. Returns the new depth and the pixels to move. */
export function carry(dy: number, { tilt, depth, r }: { tilt: number; depth: number; r: number }) {
  const lean = Math.sin(tilt * rad)
  const next = clamp(depth - (dy / r) * R * lean, 0, 700)
  const left = dy * lean ** 2 + ((next - depth) / R) * r * lean
  return { depth: next, y: dy - left * (1 - Math.min(1, 4 * Math.cos(tilt * rad))) }
}

export type Axes = [XYZ, XYZ, XYZ]
export function camera({ lat, lon, tilt, turn }: Angles & { lat: number; lon: number }): Axes {
  const e = xyz(0, lon + 90),
    n = xyz(lat + 90, lon),
    up = xyz(lat, lon)
  const rotate = (a: XYZ, b: XYZ, angle: number) =>
    a.map((x, k) => x * Math.cos(angle * rad) + b[k] * Math.sin(angle * rad)) as XYZ
  const right = rotate(e, n, turn),
    away = rotate(n, e, -turn)
  return [right, rotate(away, up, tilt), rotate(up, away, -tilt)]
}

/** The point in the middle of the screen, which the view turns about. */
export type Focus = { lat: number; lon: number; depth: number }

/** As the globe tilts, guide a location near the limb into the detailed
 * part of the fit. Use the projected width and height of the inner arc
 * to ease the pointer offset inward. Leave overhead navigation unchanged.
 * Returns the share of the offset to keep. */
export function inward(dx: number, dy: number, tilt: number, detail: number) {
  const height = Math.sin(tilt * rad + innerAngle) - Math.sin(tilt * rad)
  return 1 - detail + detail / Math.hypot(1, dx / Math.sin(innerAngle), dy / height)
}

/** The place under a point on screen, in the layer at a given depth. Offsets
 * are measured from the focus, right and down, in Earth radii. */
export function underPointer(dx: number, dy: number, axes: Axes, focus: Focus, depth = 0): XYZ | undefined {
  const at = onEarth(xyz(focus.lat, focus.lon), focus.depth)
  return facing(dot(at, axes[0]) + dx, dot(at, axes[1]) - dy, axes, depth / R)
}

/** Find the map center, `focus.depth` below which the view is aimed, that keeps
 * a point at its own depth under a gesture as the globe grows, tilts and turns.
 * A sphere has a direct answer when both depths are equal. Start there and
 * correct for what it misses. */
export function centerOn(point: XYZ, depth: number, dx: number, dy: number, focus: Angles & { lon: number; depth: number }) {
  const p = onEarth(point, depth)
  const k = 1 - depth / R
  let x = dx / k,
    y = (dy - ((depth - focus.depth) / R) * Math.sin(focus.tilt * rad)) / k
  let best: { lat: number; lon: number } | undefined
  for (let i = 0; i < 16; i++) {
    const next = centerOnSphere(point, x, y, focus)
    if (!next) return
    best = next
    const [right, up] = camera({ ...focus, ...next })
    const at = onEarth(xyz(next.lat, next.lon), focus.depth)
    const away = p.map((v, j) => v - at[j]) as XYZ
    const [u, v] = [dx - dot(away, right), dy + dot(away, up)]
    if (Math.hypot(u, v) < 1e-12) break
    x += u / k
    y += v / k
  }
  return best
}

/** At 0°N, 0°E the axes are up, east, north. Near a pole some screen
 * positions are unreachable with north fixed. */
function centerOnSphere(point: XYZ, dx: number, dy: number, view: Angles & { lon: number }) {
  const [right, above, eye] = camera({ lat: 0, lon: 0, tilt: view.tilt, turn: view.turn })
  const rise = Math.sin(view.tilt * rad) - dy
  const front = 1 - dx * dx - rise * rise
  if (front <= 0) return
  const [up, east, north] = right.map((x, i) => dx * x + rise * above[i] + Math.sqrt(front) * eye[i])
  const [x, y, z] = point
  const flat = x * x + y * y - east * east
  if (flat < 1e-10) return
  // Choose the solution on the same side of the pole as the previous frame.
  const side = x * Math.cos(view.lon * rad) + y * Math.sin(view.lon * rad)
  const along = Math.sign(side) * Math.sqrt(flat)
  const lat = wrap((Math.atan2(z, along) - Math.atan2(north, up)) / rad)
  if (Math.abs(lat) > 90) return
  return { lat, lon: wrap((Math.atan2(y, x) - Math.atan2(east, along)) / rad) }
}

// Both the atlas and the location trial export a weighted mixture. Only
// the atlas has separate diagnostics for agreement with outside evidence.
export type Component = Patch & { weight: number }
export type Fit = { fit: { events: number; years: number[] }; patches: Component[] }
export interface Surface {
  /** Positions in units of R, with km below ground beside them. */
  points: Float32Array
  depth: Float32Array
  normal: Float32Array
  triangles: Uint32Array
}

/** Deterministic quadrature of the curved Gaussian mixture for the distant
 * globe. Samples contribute to a continuous glow, never to catalog counts. */
export function cloud(patches: Component[]) {
  const cloud: number[] = []
  function reverse(i: number, base: number) {
    let t = 0
    for (let f = 1 / base; i > 0; f /= base, i = Math.floor(i / base)) t += f * (i % base)
    return t
  }
  let i = 0
  for (const p of patches) {
    const o = ecef(p.origin)
    const [a, b, n] = p.axes
    for (let j = 0, count = Math.round(96000 * p.weight); j < count; j++) {
      const d = Math.sqrt(-2 * Math.log(reverse(++i, 2))),
        t = 2 * Math.PI * reverse(i, 3)
      const x = p.spread[0] * d * Math.cos(t),
        y = p.spread[1] * d * Math.sin(t)
      const z =
        height(p, x, y) + p.sigma * Math.sqrt(-2 * Math.log(reverse(i, 5))) * Math.cos(2 * Math.PI * reverse(i, 7))
      const at = o.map((v, k) => v + x * a[k] + y * b[k] + z * n[k]) as XYZ
      const depth = geodetic(at)[2]
      if (depth >= 0 && depth <= 700) cloud.push(...at.map((x) => x / R))
    }
  }
  return Float32Array.from(cloud)
}

/** Place grid vertices where the catalog's hypocenters are drawn.
 * Average area-weighted normals over each fan for continuous lighting. */
export function geometry(
  positions: Float32Array,
  triangles: Uint32Array,
  position: (x: number, y: number, z: number) => XYZ,
): Surface {
  // Grid z is positive down. Reverse winding in the right-handed Earth frame.
  for (let i = 0; i < triangles.length; i += 3) {
    const second = triangles[i + 1]
    triangles[i + 1] = triangles[i + 2]
    triangles[i + 2] = second
  }
  const points = new Float32Array(positions.length),
    normal = new Float32Array(positions.length),
    depths = new Float32Array(positions.length / 3)
  for (let i = 0; i < points.length; i += 3) {
    const [lat, lon, depth] = position(positions[i], positions[i + 1], positions[i + 2])
    points.set(onEarth(xyz(lat, lon), depth), i)
    depths[i / 3] = depth
  }
  for (let i = 0; i < triangles.length; i += 3) {
    const a = triangles[i] * 3,
      b = triangles[i + 1] * 3,
      c = triangles[i + 2] * 3
    for (let k = 0; k < 3; k++) {
      const j = (k + 1) % 3,
        l = (k + 2) % 3
      const v =
        (points[b + j] - points[a + j]) * (points[c + l] - points[a + l]) -
        (points[b + l] - points[a + l]) * (points[c + j] - points[a + j])
      normal[a + k] += v
      normal[b + k] += v
      normal[c + k] += v
    }
  }
  for (let i = 0; i < points.length; i += 3) {
    const length = Math.hypot(normal[i], normal[i + 1], normal[i + 2]) || 1
    for (let k = 0; k < 3; k++) normal[i + k] /= length
  }
  return { points, depth: depths, normal, triangles }
}
