// The shape of the Earth as the globe draws it: the WGS84 ellipsoid, at true
// scale. Its radius is 21 km greater at the equator than at the poles.
//
// Map latitude is the angle of the vertical, not of the line to Earth's center.
// So xyz(lat, lon) is exactly the direction of up at a place, and everything
// stored on the unit sphere stays as it is. Only the last step, from a place to
// its position in space, needs the ellipsoid. A place faces the reader when up
// does, and depth runs straight down against it.
//
// Lengths are in units of R, the mean radius that the rest of the atlas uses.
import { R, dot, type XYZ } from './catalog.ts'
import type { Scene } from './earth.ts'
import type { Axes } from './subsurface.ts'

/** Semi-axes in km. They match patches.ts, which the fits were made with. */
export const equatorial = 6378.137
export const polar = 6356.752314245
const A = equatorial / R
const B = polar / R
const E2 = 1 - (polar / equatorial) ** 2

/** Position of a point given as up × (1 - depth / R), the form in which the
 * atlas keeps slabs. A plain unit vector lies on the ground. The point can be
 * moved straight down by a further depth in km. */
export function onEarth(p: XYZ, depth = 0): XYZ {
  // Called for thousands of points a frame, where Math.hypot is slow.
  const length = Math.sqrt(p[0] * p[0] + p[1] * p[1] + p[2] * p[2])
  const x = p[0] / length,
    y = p[1] / length,
    z = p[2] / length
  // Distance along the vertical from the ground to the polar axis.
  const n = A / Math.sqrt(1 - E2 * z * z)
  const above = length - 1 - depth / R
  return [(n + above) * x, (n + above) * y, (n * (1 - E2) + above) * z]
}

/** Up and depth in units of R at a position, the inverse of `onEarth`. One
 * correction is enough: down to 700 km it is within a few meters. */
export function ground([x, y, z]: XYZ): { up: XYZ; depth: number } {
  const toward = (k: number): XYZ => {
    const length = Math.hypot(x, y, z * k)
    return [x / length, y / length, (z * k) / length]
  }
  const below = (up: XYZ) => A * Math.sqrt(1 - E2 * up[2] * up[2]) - (x * up[0] + y * up[1] + z * up[2])
  const first = toward(1 / (1 - E2))
  const n = A / Math.sqrt(1 - E2 * first[2] * first[2])
  const up = toward(1 / (1 - (E2 * n) / (n - below(first))))
  return { up, depth: below(up) }
}

/** Where a place appears on the canvas. It is in view while z is positive. */
export function screen(v: Pick<Scene, 'x' | 'y' | 'r'>, [right, up, eye]: Axes, p: XYZ, depth = 0) {
  const q = onEarth(p, depth)
  return { x: v.x + dot(q, right) * v.r, y: v.y - dot(q, up) * v.r, z: dot(p, eye) }
}

/** The outline seen from far away is an ellipse. Its long half is the equatorial
 * radius, and its short half lies along the axis that Earth turns about. */
export function outline([right, up, eye]: Axes) {
  return { long: A, polar: B, short: Math.hypot(A * eye[2], B * Math.hypot(right[2], up[2])), angle: Math.atan2(up[2], right[2]) }
}
/** Distance from the center of the globe as a share of the way to its outline. */
export function rho(x: number, y: number, [right, up, eye]: Axes) {
  const short = (A * eye[2]) ** 2 + B * B * (right[2] ** 2 + up[2] ** 2)
  const along = x * right[2] + y * up[2]
  return Math.sqrt(x * x + y * y + (along * along * (A * A - B * B)) / short) / A
}

/** Up at the visible point under a position on screen, measured right and up
 * from Earth's center. The ground at `depth` below sea level is itself almost
 * an ellipsoid, to within a few meters, so one formula serves both. */
export function facing(x: number, y: number, [right, up, eye]: Axes, depth = 0): XYZ | undefined {
  const size = [A - depth, A - depth, B - depth]
  const from = right.map((v, i) => (x * v + y * up[i]) / size[i]) as XYZ
  const ray = eye.map((v, i) => v / size[i]) as XYZ
  const a = dot(ray, ray),
    b = dot(from, ray)
  const inside = b * b - a * (dot(from, from) - 1)
  if (inside <= 0) return
  const t = (Math.sqrt(inside) - b) / a
  const n = from.map((v, i) => (v + t * ray[i]) / size[i]) as XYZ
  const length = Math.hypot(...n)
  return [n[0] / length, n[1] / length, n[2] / length]
}

/** The same shape for the shaders, whose points are along the screen's right,
 * up and eye directions. `pole` is the axis of rotation in that frame. */
export const shape = `
const float A = ${A.toFixed(9)}, B = ${B.toFixed(9)}, E2 = ${E2.toFixed(12)};
/** Position of the ground where up is n. */
vec3 surface(vec3 n, vec3 pole) {
  float z = dot(n, pole), k = A / sqrt(1. - E2 * z * z);
  return k * (n - E2 * z * pole);
}
/** Up at a position, with depth in units of R. See ground in ellipsoid.ts. */
vec4 ground(vec3 q, vec3 pole) {
  float z = dot(q, pole);
  vec3 n = normalize(q + pole * z * (E2 / (1. - E2)));
  float s = dot(n, pole), w = sqrt(1. - E2 * s * s), k = A / w;
  float g = E2 * k / (k - A * w + dot(q, n));
  n = normalize(q + pole * z * (g / (1. - g)));
  s = dot(n, pole);
  return vec4(n, A * sqrt(1. - E2 * s * s) - dot(q, n));
}
/** Distance from the center as a share of the way to the outline. */
float rho(vec2 s, vec3 pole) {
  float along = dot(s, pole.xy), fall = A * A - B * B;
  return sqrt(dot(s, s) + along * along * fall / (B * B + fall * pole.z * pole.z)) / A;
}
/** Height toward the reader at which the ray through s leaves an ellipsoid with
 * these half axes, as x. Below zero, y says that the ray misses. */
vec2 leave(vec2 s, vec3 pole, float a, float b) {
  float f = a * a / (b * b) - 1.;
  float z = dot(s, pole.xy), k = 1. + f * pole.z * pole.z, h = f * z * pole.z;
  float inside = h * h - k * (dot(s, s) + f * z * z - a * a);
  return vec2((sqrt(max(inside, 0.)) - h) / k, inside);
}
`
/** The axis of rotation as seen on screen. */
export const pole = ([right, up, eye]: Axes): XYZ => [right[2], up[2], eye[2]]
