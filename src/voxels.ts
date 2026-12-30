// The fitted density around one site, packed for the GPU, and the arithmetic
// that the renderer, the earthquake dots and the pointer must agree on.
import { dot, rad, R, xyz, type XYZ } from './catalog.ts'
import { radius } from './subsurface.ts'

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
