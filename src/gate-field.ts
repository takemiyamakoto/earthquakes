// The gate is applied in coefficient space BEFORE projecting to the
// globe. Two magnitude bands propose changes to the same quadratic.
import { contrast } from './clean-geometry.ts'
import { scale, type Direction } from './novel-geometry.ts'
import { transport, interval } from './support.ts'
import type { Fit } from './subsurface.ts'
import type { Cells } from './outlook.ts'
import type { LearningEvent } from './learning-data.ts'
import { day } from './feed.ts'

const group = (k: number) => (k === 0 ? 0 : k < 3 ? 1 : 2)
// Keep slope and curvature vectors intact. Agreement is measured
// between the two gradients before the signed step sizes are applied.
export function partition(directions: Direction[], signed: number[]) {
  const n = directions[0]?.theta.length
  if (
    directions.length !== 4 ||
    n % 6 ||
    directions.some((d) => d.theta.length !== n || !d.theta.every(Number.isFinite)) ||
    signed.length !== 12 ||
    !signed.every(Number.isFinite)
  )
    throw Error('Invalid proposals')
  const motions = Array.from({ length: 4 }, () => new Float64Array(n))
  for (let a = 0; a < 4; a += 2) {
    const x = directions[a].theta,
      y = directions[a + 1].theta
    for (let j = 0; j < n; j += 6) {
      const agree = [
        x[j] * y[j],
        x[j + 1] * y[j + 1] + x[j + 2] * y[j + 2],
        x[j + 3] * y[j + 3] + x[j + 4] * y[j + 4] + x[j + 5] * y[j + 5],
      ]
      for (let k = 0; k < 6; k++) {
        const g = group(k)
        motions[a + Number(agree[g] > 0)][j + k] =
          scale * (x[j + k] * signed[a * 3 + g] + y[j + k] * signed[a * 3 + 3 + g])
      }
    }
  }
  return motions
}
export function gatedShape(motions: Float64Array[], gates: number[]) {
  if (
    gates.length !== 12 ||
    !gates.every((x) => x >= 0 && x <= 1) ||
    motions.length !== 4 ||
    motions.some((v) => v.length % 6 !== 0 || v.length !== motions[0].length || !v.every(Number.isFinite))
  )
    throw Error('Invalid movement gate')
  const theta = new Float64Array(motions[0].length)
  for (const [a, v] of motions.entries())
    for (let j = 0; j < theta.length; j++) theta[j] += v[j] * gates[3 * a + group(j % 6)]
  return { theta, rates: new Float64Array(theta.length / 6) }
}
export function gatedField(
  cells: Cells,
  fit: Fit,
  reports: LearningEvent[],
  background: Float64Array,
  history: Float32Array,
  prior: Float32Array,
  signed: number[],
  start: number,
) {
  const advance = transport(cells, fit, reports, background, history, prior)
  const lens = contrast(cells, fit),
    n = cells.n
  const trust = Float64Array.from(background, (_, i) => {
    const s = Math.expm1(history[12 * i]) + Math.expm1(history[12 * i + 1])
    return Math.sqrt((0.15 + s) / (2 + s))
  })
  function update(since: number) {
    const state = advance(since)
    const motions = partition(state.dirs, signed)
    const features = new Float64Array(n * 12)
    for (const [a, v] of motions.entries()) {
      const p = lens.project(v).projected
      for (let i = 0; i < n; i++)
        for (let k = 0; k < 3; k++) features[12 * i + 3 * a + k] = p[3 * i + k] * trust[i]
    }
    return { features, motions, state, since }
  }
  let last: ReturnType<typeof update> | undefined
  function frame(time: number) {
    if (!Number.isSafeInteger(time) || time < start || time % day) throw RangeError('Expected a UTC midnight')
    const since = start + Math.floor((time - start) / (interval * day)) * interval * day
    if (last?.since !== since) last = update(since)
    return last
  }
  return frame
}

// Depth-free corroboration. At most one contribution per magnitude
// band per day per receiving cell, so a swarm cannot dominate a field.
export function activity(cells: Cells, reports: LearningEvent[], start: number, end: number) {
  if (!Number.isSafeInteger(start) || !Number.isSafeInteger(end) || start % day || end % day || end <= start)
    throw Error('Invalid activity window')
  const days = Array.from({ length: (end - start) / day + 28 }, () => new Map<number, number>())
  const n = cells.n
  for (const e of reports) {
    if (e.time < start - 28 * day || e.time >= end || e.mag < 4) continue
    const d = days[28 + Math.floor((e.time - start) / day)]
    const a = e.mag < 4.8 ? 0 : n
    const m = Math.min(4, 10 ** (0.45 * (e.mag - (a ? 5 : 4.4))))
    cells.near(e.lat, e.lon, 190, (i, _x, _y, r) => {
      const w = m * Math.exp(-0.5 * (r / 55) ** 2)
      const j = i + a
      if (w > (d.get(j) ?? 0)) d.set(j, w)
    })
  }
  return (t: number) => {
    if (!Number.isInteger(t) || t < 0 || t >= days.length - 28) throw RangeError('Invalid issue day')
    const x = new Float64Array(4 * n)
    for (let lag = 1; lag <= 28; lag++) {
      const a = lag <= 2 ? 0 : 2 * n
      for (const [j, v] of days[28 + t - lag]) x[a + j] += v
    }
    return x
  }
}
