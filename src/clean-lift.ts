// Products of the already available reporting, depth and activity fields.
// This calibration is the same in the scorer and the browser.
export function lift(x: Float32Array | Float64Array, j: number, v: Float64Array) {
  const a = x[j] + x[j + 1] + x[j + 2],
    b = x[j + 4] + x[j + 5] + x[j + 6]
  const d = x[j + 8],
    support = x[j + 9],
    rate = x[j + 10],
    activity = x[j + 11]
  v[0] = a * a
  v[1] = b * b
  v[2] = a * b
  v[3] = (a + b) * d
  v[4] = d * activity
  v[5] = (a + b) * support
  v[6] = Math.max(0, d)
  v[7] = rate * rate
  v[8] = activity * activity
  v[9] = rate * activity
  v[10] = (a + b) * activity
  v[11] = Math.max(0, activity)
}

import type { Basis, CleanRule } from './clean-geometry.ts'
import type { Direction } from './novel-geometry.ts'

export type Adjustment = { through: number; count: number; model: number[]; fixed: number[] }
const clip = (x: number) => Math.min(5, Math.max(-5, x))
export function adjustedMaps(
  basis: Basis,
  dirs: Direction[],
  p: Float64Array,
  rule: { model: CleanRule; fixed: CleanRule },
  adjustment: Adjustment,
) {
  const x = new Float64Array(24),
    u = new Float64Array(12)
  const maps = Array.from({ length: 4 }, () => new Float64Array(p.length))
  const totals = new Float64Array(4)
  const b = rule.model,
    fit = rule.fixed
  for (let i = 0; i < p.length; i++) {
    if (!p[i]) continue
    basis.features(i, p[i], dirs, x)
    lift(x, 0, u)
    let y = 0,
      z = 0,
      v = 0,
      h = 0
    for (let j = 0; j < 12; j++) {
      y += x[j] * b.level[j] + u[j] * adjustment.model[j]
      z += x[j] * fit.level[j] + u[j] * adjustment.fixed[j]
      if (j < 6) h += x[12 + j] * b.shape[j]
      else v += x[12 + j] * b.shape[j]
    }
    totals[0] += maps[0][i] = p[i] * Math.exp(clip(y + h + v))
    totals[1] += maps[1][i] = p[i] * Math.exp(clip(y))
    totals[2] += maps[2][i] = p[i] * Math.exp(clip(z))
    totals[3] += maps[3][i] = p[i] * Math.exp(clip(y + h))
  }
  for (const [j, m] of maps.entries()) {
    if (!(totals[j] > 0 && Number.isFinite(totals[j]))) throw Error('Invalid adjusted probability')
    for (let i = 0; i < m.length; i++) m[i] /= totals[j]
  }
  return { full: maps[0], off: maps[1], refitted: maps[2], staticUpdate: maps[3] }
}
