// Learn from the amount of evidence for a deformation as well as its
// sign. Incoming observations are time, magnitude and epicenter only.
import { day } from './feed.ts'
import type { Cells } from './outlook.ts'
import type { Fit } from './subsurface.ts'
import type { LearningEvent } from './learning-data.ts'
import { contrast, type Basis, type CleanRule } from './clean-geometry.ts'
import { lift } from './clean-lift.ts'
import { scale, type Direction } from './novel-geometry.ts'

export const interval = 7
export const width = 36
const limit = (v: number) => Math.max(-3, Math.min(3, v))
const sum = (v: Float64Array) => v.reduce((s, x) => s + x, 0)
export function recent(cells: Cells, reports: LearningEvent[], time: number) {
  const n = cells.n,
    counts = new Float64Array(2 * n),
    last = new Int32Array(2 * n)
  let previous = -Infinity
  for (const e of reports) {
    const age = (time - e.time) / day
    if (age <= 0 || age > 91 || e.mag < 4) continue
    if (!Number.isFinite(age) || e.time < previous) throw Error('Invalid trigger ordering')
    previous = e.time
    const bin = Math.ceil(age / 7),
      i = cells.index(e.lat, e.lon) + (e.mag < 4.8 ? n : 0)
    if (last[i] !== bin) counts[i] += 2 ** (-(bin - 1) / 5)
    last[i] = bin
  }
  return counts
}
export function transport(
  cells: Cells,
  fit: Fit,
  reports: LearningEvent[],
  background: Float64Array,
  history: Float32Array,
  prior: Float32Array,
) {
  const n = cells.n,
    grid = contrast(cells, fit)
  if (
    history.length !== 12 * n ||
    !history.every(Number.isFinite) ||
    prior.length !== 10 * n ||
    background.length !== n
  )
    throw Error('Invalid spatial inputs')
  const total = sum(background)
  const trust = Float64Array.from(background, (_, i) => {
    const support = Math.expm1(history[12 * i]) + Math.expm1(history[12 * i + 1])
    return Math.sqrt((0.15 + support) / (2 + support))
  })
  function residual(y: Float64Array) {
    const rate = sum(y) / total
    return Float64Array.from(y, (v, i) => {
      const mu = rate * background[i]
      return trust[i] * limit((v - mu) / Math.sqrt(1 + mu))
    })
  }
  const historical = [8, 9].map((j) =>
    grid.direction(residual(Float64Array.from(background, (_, i) => prior[10 * i + j]))),
  )
  function frame(time: number) {
    const counts = recent(cells, reports, time)
    const errors = [0, n].map((j) => residual(counts.subarray(j, j + n)))
    const dirs = [...historical, ...errors.map(grid.direction)]
    const projected = new Float64Array(n * 12)
    for (let a = 0; a < 4; a++) {
      const v = dirs[a].projected
      for (let i = 0; i < n; i++)
        for (let k = 0; k < 3; k++) projected[12 * i + 3 * a + k] = scale * trust[i] * v[3 * i + k]
    }
    return { dirs, errors, projected }
  }
  return frame
}
type Step = ReturnType<ReturnType<typeof transport>>
export type Coefficients = { linear: number[]; signed: number[]; evidence: number[] }
export type SupportModel = {
  through: number
  count: number
  model: Coefficients
  fixed: Coefficients
  tilt: number
}
export type Offset = { base: CleanRule; interaction: number[] }
export function encoder(basis: Basis, history: Float32Array, offset: Offset) {
  const x = new Float64Array(24),
    u = new Float64Array(12)
  return (i: number, p: number, cols: Direction[], step: Step, row: Float64Array) => {
    // Use only the level coordinates, independently of the earlier
    // forecast's deformation. Every new update is learned on top of this.
    basis.features(i, p, cols, x)
    lift(x, 0, u)
    let base = 0
    for (let j = 0; j < 12; j++) {
      row[j] = history[12 * i + j]
      row[24 + j] = step.projected[12 * i + j]
      base += offset.base.level[j] * x[j] + offset.interaction[j] * u[j]
    }
    row[12] = x[9]
    row[13] = Math.abs(x[8])
    row[14] = x[10]
    row[15] = x[11]
    row[16] = x[9] * x[10]
    row[17] = x[8] * x[11]
    row[18] = step.errors[0][i]
    row[19] = step.errors[1][i]
    for (let j = 0; j < 4; j++) {
      const k = 24 + 3 * j
      row[20 + j] = Math.abs(row[k]) + Math.abs(row[k + 1]) + Math.abs(row[k + 2])
    }
    return Math.max(-5, Math.min(5, base))
  }
}
