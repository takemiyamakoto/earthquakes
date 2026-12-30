import { mask } from './learning.ts'
import { width, stationary, type Mode } from './warp-field.ts'

export type MotionRule = { weights: number[]; tail: number; emphasis: number }
export function validate(b: MotionRule) {
  if (
    ![0, 0.25].includes(b.tail) ||
    !Number.isFinite(b.emphasis) ||
    b.emphasis < 0 ||
    b.weights.length !== width ||
    !b.weights.every(Number.isFinite) ||
    b.weights.reduce((s, x) => s + Math.abs(x), 0) > 2.000000001
  )
    throw Error('Invalid motion weights')
}
export function cutoff(q: Float64Array) {
  const selected = mask(q)
  let cut = Infinity
  for (let i = 0; i < q.length; i++) if (selected[i]) cut = Math.min(cut, q[i])
  if (!(cut > 0 && Number.isFinite(cut))) throw Error('Not enough eligible cells')
  return cut
}
// Apply a taper to the projected displacement. A cell's distance from
// the boundary is measured AFTER the fixed reporting calibration.
export const windowWeight = (z: number, tail: number) =>
  tail + (1 - tail) * Math.max(0, Math.min(1, (2.2 - Math.abs(z)) / 1.5))
export function maps(q: Float64Array, columns: Float64Array[], b: MotionRule, cut = cutoff(q)) {
  validate(b)
  if (!(cut > 0 && Number.isFinite(cut))) throw Error('Invalid cutoff')
  const p = new Float64Array(q.length),
    past = p.slice()
  if (columns.length !== width || columns.some((v) => v.length !== p.length))
    throw Error('Invalid projections')
  let z = 0,
    s = 0
  for (let i = 0; i < q.length; i++) {
    if (q[i] === 0) continue
    if (!(q[i] > 0 && Number.isFinite(q[i]))) throw Error('Invalid probability')
    const a = windowWeight(Math.log(q[i] / cut), b.tail)
    let v = 0,
      r = 0
    if (a) {
      for (let k = 0; k < stationary; k++) v += b.weights[k] * columns[k][i]
      for (let k = stationary; k < width; k++) r += b.weights[k] * columns[k][i]
    }
    if (!Number.isFinite(v + r)) throw Error('Invalid projection')
    z += p[i] = q[i] * Math.exp(Math.max(-0.65, Math.min(0.65, a * (v + r))))
    s += past[i] = q[i] * Math.exp(Math.max(-0.65, Math.min(0.65, a * v)))
  }
  if (!(z > 0 && s > 0 && Number.isFinite(z + s))) throw Error('Invalid shift normalization')
  for (let i = 0; i < q.length; i++) {
    p[i] /= z
    past[i] /= s
  }
  return { full: p, historical: past }
}
export const columnsOf = (modes: Mode[]) => modes.map((m) => m.projection)
