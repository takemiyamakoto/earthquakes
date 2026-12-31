// The fitted density around one site, packed for the GPU, and the arithmetic
// that the renderer, the earthquake dots and the pointer must agree on.
import { dot, rad, R, xyz, type XYZ } from './catalog.ts'
import { facing, ground, onEarth } from './ellipsoid.ts'
import { radius, type Axes } from './subsurface.ts'

export interface Voxels {
  /** Four numbers per sample, east then north then down. The first is the
   * base-10 log of fitted events per million cubic km. The others are its
   * second differences along each axis, for `blend`. */
  field: Float32Array
  size: [number, number, number]
  /** The highest log within one sample of every second one, for dimming dots. */
  haze: Float32Array
  hazeSize: [number, number, number]
  /** The highest value within reach of each block, on the same log scale. */
  blocks: Float32Array
  blockSize: [number, number, number]
  /** The highest value anywhere, to tell when a level has no shape here. */
  peak: number
}
export const floor = -8
export const block = 4
/** Fitted events per million cubic km. Each shell holds the denser ones. */
export const levels = [1, 10, 100]

/** A sheet can be thinner than the sample spacing. Its log density is close
 * to quadratic, where a linear filter errs by u(1 - u)/2 times the second
 * difference along each axis. Storing those lets the shader undo the error.
 * They are never positive inside one Gaussian. Where two of them meet the
 * difference turns positive and says nothing about either, so leave it out. */
export const blend = (value: number, second: number, u: number) => value - 0.5 * u * (1 - u) * second

export function voxels(values: Float32Array, nx: number, ny: number, nz: number): Voxels {
  const field = new Float32Array(4 * values.length)
  const least = 10 ** floor
  const blockSize = [nx, ny, nz].map((n) => Math.ceil(n / block)) as [number, number, number]
  const [bx, by, bz] = blockSize
  const top = new Float32Array(bx * by * bz).fill(floor)
  let peak = floor
  for (let k = 0, i = 0; k < nz; k++)
    for (let j = 0; j < ny; j++) {
      const row = bx * (((j / block) | 0) + by * ((k / block) | 0))
      for (let h = 0; h < nx; h++, i++) {
        const v = values[i] > least ? Math.log10(values[i]) : floor
        field[4 * i] = v
        const b = row + ((h / block) | 0)
        if (v > top[b]) top[b] = v
        if (v > peak) peak = v
      }
    }
  const up = 4 * nx,
    down = up * ny
  for (let k = 0, at = 0; k < nz; k++)
    for (let j = 0; j < ny; j++)
      for (let h = 0; h < nx; h++, at += 4) {
        const v = field[at]
        if (v === floor) continue
        if (h && h < nx - 1) field[at + 1] = Math.min(0, field[at - 4] + field[at + 4] - 2 * v)
        if (j && j < ny - 1) field[at + 2] = Math.min(0, field[at - up] + field[at + up] - 2 * v)
        if (k && k < nz - 1) field[at + 3] = Math.min(0, field[at - down] + field[at + down] - 2 * v)
      }
  const hazeSize = [nx, ny, nz].map((n) => (n + 1) >> 1) as [number, number, number]
  const haze = new Float32Array(hazeSize[0] * hazeSize[1] * hazeSize[2]).fill(floor)
  for (let k = 0, i = 0; k < nz; k++)
    for (let j = 0; j < ny; j++)
      for (let h = 0; h < nx; h++, i++) {
        const v = field[4 * i]
        if (v === floor) continue
        // An odd sample lies between two kept ones and counts for both.
        for (let c = k >> 1; c <= Math.min(hazeSize[2] - 1, (k + 1) >> 1); c++)
          for (let b = j >> 1; b <= Math.min(hazeSize[1] - 1, (j + 1) >> 1); b++)
            for (let a = h >> 1; a <= Math.min(hazeSize[0] - 1, (h + 1) >> 1); a++) {
              const at = a + hazeSize[0] * (b + hazeSize[1] * c)
              if (v > haze[at]) haze[at] = v
            }
      }
  // Include every neighbor, so a ray may cross an empty block in one step.
  const blocks = new Float32Array(top.length)
  for (let k = 0, i = 0; k < bz; k++)
    for (let j = 0; j < by; j++)
      for (let h = 0; h < bx; h++, i++) {
        let most = floor
        for (let c = Math.max(0, k - 1); c <= Math.min(bz - 1, k + 1); c++)
          for (let b = Math.max(0, j - 1); b <= Math.min(by - 1, j + 1); b++)
            for (let a = Math.max(0, h - 1); a <= Math.min(bx - 1, h + 1); a++) most = Math.max(most, top[a + bx * (b + by * c)])
        blocks[i] = most
      }
  return { field, size: [nx, ny, nz], haze, hazeSize, blocks, blockSize, peak }
}

/** Unit vectors east, north and up at a site on the sphere. */
export function site(center: XYZ): [XYZ, XYZ, XYZ] {
  const lat = Math.asin(center[2]) / rad,
    lon = Math.atan2(center[1], center[0]) / rad
  return [xyz(0, lon + 90), xyz(lat + 90, lon), center]
}
/** Km east and north of the site and km down, undoing the grid's map. */
export function local(p: XYZ, [east, north, up]: [XYZ, XYZ, XYZ]): XYZ {
  const length = Math.hypot(...p)
  const x = dot(p, east) / length,
    y = dot(p, north) / length
  const h = Math.hypot(x, y)
  const k = h > 1e-9 ? (R * Math.atan2(h, dot(p, up) / length)) / h : R
  return [x * k, y * k, (1 - length) * R]
}

/** A vertical plane facing the reader. Everything nearer than `at` km along
 * `toward` is cut away. */
export interface Cut {
  toward: [number, number]
  at: number
}
/** Slide the plane from in front of the shape (0) to behind it (1). It passes
 * through the map center halfway, so it stays put when the grid is redrawn. */
export function cutting(share: number, turn: number, view: XYZ, axes: [XYZ, XYZ, XYZ]): Cut | undefined {
  if (!(share > 0)) return
  const toward: [number, number] = [Math.sin(turn * rad), -Math.cos(turn * rad)]
  const [x, y] = local(view, axes)
  return { toward, at: x * toward[0] + y * toward[1] + (1 - 2 * share) * 0.72 * radius }
}
export const removed = (p: XYZ, axes: [XYZ, XYZ, XYZ], { toward, at }: Cut) => {
  const [x, y] = local(p, axes)
  return Math.hypot(x, y) < radius && x * toward[0] + y * toward[1] > at
}

/** Log density at km east, north and down, as the shader reads it. */
export function density({ field, size: [nx, ny, nz] }: Voxels, [x, y, z]: XYZ) {
  if (z < 0 || z > 700 || Math.hypot(x, y) > radius) return floor
  const at = [(x / (2 * radius) + 0.5) * (nx - 1), (y / (2 * radius) + 0.5) * (ny - 1), (z / 700) * (nz - 1)]
  const low = at.map((v, k) => Math.min(Math.floor(v), [nx, ny, nz][k] - 2))
  const u = at.map((v, k) => v - low[k])
  const sum = [0, 0, 0, 0]
  for (let corner = 0; corner < 8; corner++) {
    const [a, b, c] = [corner & 1, (corner >> 1) & 1, corner >> 2]
    const share = (a ? u[0] : 1 - u[0]) * (b ? u[1] : 1 - u[1]) * (c ? u[2] : 1 - u[2])
    const i = 4 * (low[0] + a + nx * (low[1] + b + ny * (low[2] + c)))
    for (let k = 0; k < 4; k++) sum[k] += share * field[i + k]
  }
  return sum[0] - 0.5 * (u[0] * (1 - u[0]) * sum[1] + u[1] * (1 - u[1]) * sum[2] + u[2] * (1 - u[2]) * sum[3])
}

export type Spot = { point: XYZ; depth: number }
/** Follow the reader's line of sight into the ground, to the first place as
 * dense as `solid`. Failing that take the densest place on the way, if it
 * reaches `faint`. Offsets run right and up from Earth's center in Earth
 * radii, and both densities are logs. */
export function strike(volume: Voxels & { center: XYZ }, axes: Axes, x: number, y: number, solid: number, faint: number, cut?: Cut): Spot | undefined {
  const sea = facing(x, y, axes)
  if (!sea || volume.peak < faint) return
  const [right, up, eye] = axes
  const around = site(volume.center)
  const look = (t: number) => {
    const g = ground(right.map((v, k) => v * x + up[k] * y + eye[k] * t) as XYZ)
    const p = g.up.map((v) => v * (1 - g.depth)) as XYZ
    const value = cut && removed(p, around, cut) ? floor : density(volume, local(p, around))
    return { point: g.up, depth: Math.max(0, g.depth * R), value }
  }
  // The sampled column fits inside a ball of this size about its middle.
  const middle = dot(onEarth(volume.center, 350), eye),
    reach = 1100 / R,
    step = 5 / R
  // Start just under the ground, where rounding can't leave the first sample.
  let near = Math.min(dot(onEarth(sea), eye), middle + reach) - 1e-6
  let best: ReturnType<typeof look> | undefined
  for (let t = near; t > middle - reach; t -= step) {
    const here = look(t)
    if (here.value >= solid) {
      let far = t
      for (let i = 0; i < 8 && near > far; i++) {
        const half = (near + far) / 2
        if (look(half).value >= solid) far = half
        else near = half
      }
      best = look(far)
      break
    }
    if (here.value >= faint && here.value > (best?.value ?? floor)) best = here
    near = t
  }
  return best && { point: best.point, depth: best.depth }
}
