// Directions of change of the six coefficients of each fitted patch.
// Projecting a direction uses the same depth-weighted volume derivative
// that mapped its spatial residuals into the patch in the first place.
import { contrast } from './clean-geometry.ts'
import { day } from './feed.ts'
import { recent } from './support.ts'
import type { Cells } from './outlook.ts'
import type { LearningEvent } from './learning-data.ts'
import type { Fit } from './subsurface.ts'

export const width = 12
export const stationary = 8
export type Mode = { theta: Float64Array; projection: Float64Array }
const bound = (v: number) => Math.max(-3, Math.min(3, v))
const sum = (x: Float64Array) => x.reduce((a, b) => a + b, 0)
export function move(modes: Mode[], weights: number[]) {
  const d = modes[0]?.theta.length
  if (
    !d ||
    d % 6 ||
    modes.length !== width ||
    modes.some((m) => m.theta.length !== d) ||
    weights.length !== width ||
    !weights.every(Number.isFinite)
  )
    throw Error('Invalid motion')
  const theta = new Float64Array(d)
  for (const [k, m] of modes.entries()) for (let j = 0; j < d; j++) theta[j] += weights[k] * m.theta[j]
  if (!theta.every(Number.isFinite)) throw Error('Invalid movement')
  return { theta, rates: new Float64Array(d / 6) }
}
export type Archive = {
  history: Float32Array
  reporting: Float32Array
  quality: Float32Array
  errors: Float32Array
}
export function warpField(
  cells: Cells,
  fit: Fit,
  reports: LearningEvent[],
  start: number,
  { history, reporting, quality, errors }: Archive,
) {
  const n = cells.n
  for (const [x, d] of [
    [history, 12],
    [reporting, 10],
    [quality, 12],
    [errors, 4],
  ] as const)
    if (x.length !== n * d || !x.every(Number.isFinite)) throw Error('Invalid prior grid')
  if (
    errors.some((v) => v < 0) ||
    !Number.isSafeInteger(start) ||
    start % day ||
    fit.fit.years[1] >= new Date(start).getUTCFullYear()
  )
    throw Error('Invalid prefix')
  const lens = contrast(cells, fit)
  const make = (f: (i: number) => number) => Float64Array.from({ length: n }, (_, i) => f(i))
  function mode(theta: Float64Array<ArrayBuffer>): Mode {
    const p = lens.project(theta).projected
    return { theta, projection: make((i) => p[3 * i] + p[3 * i + 1] + p[3 * i + 2]) }
  }
  const direction = (f: (i: number) => number) => mode(lens.direction(make((i) => bound(f(i)))).theta)
  const total = sum(lens.marked)
  // Observed first-event counts vs the probability assigned in older
  // two-year forecasts. Shrink thin cells toward zero residual.
  const discrepancy = (k: number) =>
    direction((i) => Math.log((errors[4 * i + k] + 1) / (errors[4 * i + k + 1] + 1)))
  const large = make((i) => reporting[10 * i + 8]),
    small = make((i) => reporting[10 * i + 9])
  const occupancy = (x: Float64Array) => {
    const a = sum(x) / Math.max(1e-12, total)
    return direction((i) => Math.log((1 + x[i]) / (1 + a * lens.marked[i])))
  }
  const fine = make((i) => Math.expm1(history[i * 12]) + Math.expm1(history[i * 12 + 1]))
  const trust = make((i) => Math.sqrt((0.25 + fine[i]) / (2 + fine[i])))
  const base = [
    discrepancy(0),
    discrepancy(2),
    occupancy(large),
    occupancy(small),
    // Deep vs shallow support and sharp vs diffuse occupancy.
    direction((i) => trust[i] * (history[12 * i + 4] - history[12 * i + 5])),
    direction((i) => history[12 * i + 1] - Math.log1p(0.13 * Math.expm1(history[i * 12 + 3]))),
    direction((i) => trust[i] * (quality[12 * i + 4] + quality[12 * i + 5] + quality[12 * i + 2])),
    direction((i) => trust[i] * (history[i * 12 + 8] + history[i * 12 + 9])),
  ]
  // Expected spatial shares of recent reports depend on historical
  // occupancy, with the unmarked fitted volume as a sparse-cell prior.
  const mass = sum(lens.mass)
  const expected = [large, small].map((x) => {
    const total = sum(x)
    return make((i) => (0.75 * x[i]) / Math.max(1, total) + (0.25 * lens.mass[i]) / Math.max(mass, 1e-12))
  })
  function weekly(time: number) {
    const counts = recent(cells, reports, time)
    const changes = expected.map((p, k) => {
      const observed = counts.subarray(n * k, n * (k + 1)),
        z = sum(observed)
      const residual = make((i) => bound((observed[i] - p[i] * z) / Math.sqrt(1 + p[i] * z)))
      return lens.direction(residual).theta
    })
    const [a, b] = changes
    // Distinguish offsets corroborated by both bands, other offsets,
    // slopes, and curvature. A coefficient belongs to only one group.
    const directions = Array.from({ length: 4 }, () => new Float64Array(a.length))
    for (let j = 0; j < a.length; j++) {
      const g = j % 6
      const k = g === 0 ? Number(a[j] * b[j] > 0) : g < 3 ? 2 : 3
      directions[k][j] = (a[j] + b[j]) * 0.5
    }
    return [...base, ...directions.map(mode)]
  }
  let cached: { since: number; modes: Mode[] } | undefined
  return (time: number) => {
    if (!Number.isSafeInteger(time) || time % day || time < start) throw RangeError('Expected a UTC issue')
    const since = start + Math.floor((time - start) / (7 * day)) * 7 * day
    if (cached?.since !== since) cached = { since, modes: weekly(since) }
    return cached
  }
}
