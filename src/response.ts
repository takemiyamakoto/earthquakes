// A learned, event-specific update to a historical quadratic volume.
// Only events strictly before a UTC issue contribute to that forecast.
import { clamp, xyz, dot, R } from './catalog.ts'
import { day } from './feed.ts'
import { firstIssue } from './learning.ts'
import { limit, type LearningEvent } from './learning-data.ts'
import type { Cells } from './outlook.ts'
import type { Fit } from './subsurface.ts'
import { projection } from './response-geometry.ts'

export type ResponseArm = 'response' | 'plain' | 'isotropic' | 'frozen'
export interface Heads {
  fast: number[]
  slow: number[]
  spatial: number[]
  shape: number[]
}
export interface ResponseModel {
  through: number
  models: Record<Exclude<ResponseArm, 'frozen'>, Heads>
}
export const quiet = 7
const span = 90
export const width = 12
const extent = (x: number) => clamp(x, -3, 3)
const add = (x: number[], b: number[]) => {
  let z = b[0]
  for (let j = 0; j < width; j++) z += x[j] * b[j + 1]
  return z
}
export const descriptors = [
  'magnitude',
  'large',
  'nearDay',
  'nearWeek',
  'earlierMaximum',
  'localRate',
  'relativeMagnitude',
  'largeCluster',
  'support',
  'inferredDepth',
  'depthSpread',
  'deepLarge',
]
export const footprintFeatures = [
  'distance',
  'sameCell',
  'distanceByMagnitude',
  'distanceByLarge',
  'sameByLarge',
  'baseContrast',
  'contrastByLarge',
  'distanceByCluster',
  'distanceByLocalRate',
  'affinity',
  'affinityByLarge',
  'distanceByDepth',
]

function sorted(history: LearningEvent[], events: LearningEvent[], start: number, end: number) {
  const seen = new Set<string>()
  for (const list of [history, events]) {
    for (const e of list) {
      if (
        !e.id ||
        seen.has(e.id) ||
        !Number.isSafeInteger(e.time) ||
        e.time >= end ||
        (list === events) !== e.time >= start ||
        !(Math.abs(e.lat) <= 90 && Math.abs(e.lon) <= 180) ||
        !Number.isFinite(e.mag) ||
        e.mag < 4.8
      )
        throw Error('Invalid response catalog')
      seen.add(e.id)
    }
  }
  return [...history, ...events]
    .filter((e) => e.time >= start - 180 * day)
    .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
}

export function prepare(
  cells: Cells,
  base: Float64Array,
  fit: Fit,
  history: LearningEvent[],
  events: LearningEvent[],
  start: number,
  end: number,
) {
  const sum = base.reduce((a, b) => a + b, 0)
  if (
    !Number.isSafeInteger(start) ||
    !Number.isSafeInteger(end) ||
    start % day !== 0 ||
    end % day !== 0 ||
    end < start ||
    end > limit ||
    !Number.isInteger(fit.fit.years[1]) ||
    fit.fit.years[1] >= new Date(start).getUTCFullYear() ||
    base.length !== cells.n ||
    Math.abs(sum - 1) > 1e-5 ||
    !base.every((x) => x > 0 && Number.isFinite(x))
  )
    throw Error('Invalid response inputs')
  const catalog = sorted(history, events, start, end)
  const cloud = projection(cells, fit)
  const background = Float64Array.from(base, (x) => (quiet * x) / sum)
  const points = catalog.map((e) => xyz(e.lat, e.lon))
  const sources = []
  const within = Math.cos(100 / R)
  const first = catalog.findIndex((e) => e.time >= start - span * day)
  for (let s = first < 0 ? catalog.length : first; s < catalog.length; s++) {
    const e = catalog[s],
      i = cells.index(e.lat, e.lon),
      shape = cloud.source(i)
    let recent = 0,
      near = 0,
      max = 4.8
    // A previous sequence can amplify or suppress a new trigger. Never
    // count contemporaneous events toward another event's covariates.
    for (let q = s - 1; q >= 0; q--) {
      const age = (e.time - catalog[q].time) / day
      if (age > 7) break
      if (!age || dot(points[q], points[s]) < within) continue
      near++
      if (age < 1) recent++
      max = Math.max(max, catalog[q].mag)
    }
    const m = Math.min(e.mag, 8.5) - 4.8
    const large = Math.max(0, m - 0.8)
    const local = extent(Math.log(base[i] * cells.n) / 2)
    const cluster = extent(Math.log1p(near))
    const deep = shape.support * Math.min(shape.depth / 100, 3)
    const x = [
      m,
      large,
      extent(Math.log1p(recent)),
      cluster,
      extent(max - 4.8),
      local,
      Math.max(0, m - max + 4.8),
      large * cluster,
      shape.support,
      deep,
      shape.support * Math.min(shape.scatter / 60, 3),
      large * deep,
    ]
    const scale = 20 + 8 * large ** 2
    const ids: number[] = [],
      offsets: number[] = [],
      spatial: number[] = [],
      bend: number[] = []
    cells.near(e.lat, e.lon, Math.max(150, 4 * scale, 1.7 * cells.km), (k, _east, _north, r) => {
      const dest = shape.cells.get(k)
      const distance = Math.log1p(0.5 * (r / scale) ** 2)
      const contrast = extent(Math.log(base[k] / base[i]))
      const affinity = dest?.affinity ?? 0
      const same = Number(i === k)
      ids.push(k)
      offsets.push(-1.8 * distance)
      spatial.push(
        distance,
        same,
        distance * m,
        distance * large,
        same * large,
        contrast,
        contrast * large,
        distance * cluster,
        distance * local,
        affinity,
        affinity * large,
        distance * deep,
      )
      bend.push(dest?.bend ?? 0)
    })
    if (!ids.length) throw Error('Empty response footprint')
    const from = Math.max(0, Math.floor((e.time - start) / day) + 1)
    const to = Math.min((end - start) / day + 1, Math.floor((e.time - start) / day) + span + 1)
    const fast = new Float64Array(to - from),
      slow = fast.slice()
    for (let t = from; t < to; t++) {
      const age = (start + t * day - e.time) / day
      fast[t - from] = (0.012 * 10 ** (0.65 * m)) / (age + 0.12) ** 1.5
      slow[t - from] = (0.003 * 10 ** (0.65 * m)) / (age + 0.5) ** 0.7
    }
    sources.push({
      e,
      i,
      x,
      from,
      to,
      fast,
      slow,
      ids: Uint32Array.from(ids),
      offsets: Float64Array.from(offsets),
      spatial: Float64Array.from(spatial),
      bend: Float64Array.from(bend),
    })
  }
  const days = Array.from({ length: 1 + (end - start) / day }, () => ({
    active: [] as number[],
    observed: [] as number[],
  }))
  for (const [j, s] of sources.entries()) for (let t = s.from; t < s.to; t++) days[t].active.push(j)
  for (const e of catalog)
    if (e.time >= start) days[Math.floor((e.time - start) / day)].observed.push(cells.index(e.lat, e.lon))
  return { start, end, days, background, sources, cloud }
}
type Dataset = ReturnType<typeof prepare>
export type Source = Dataset['sources'][number]

export function predict(s: Source, b: Heads, arm: ResponseArm) {
  const radial = arm === 'isotropic'
  const x = radial ? s.x.map((v, j) => (j >= 8 ? 0 : v)) : s.x
  const strength = arm === 'response' ? Math.tanh(add(x, b.shape)) : 0
  const fast = Math.exp(clamp(add(x, b.fast), -5, 5))
  const slow = Math.exp(clamp(add(x, b.slow), -5, 5))
  const k = new Float64Array(s.ids.length)
  let sum = 0
  for (let i = 0; i < k.length; i++) {
    let z = 0
    for (let j = 0; j < (radial ? 9 : width); j++) z += s.spatial[i * width + j] * b.spatial[j + 1]
    k[i] = Math.exp(s.offsets[i] + clamp(z, -8, 8) + strength * s.bend[i])
    sum += k[i]
  }
  for (let i = 0; i < k.length; i++) k[i] /= sum
  return { fast, slow, k, strength, x }
}

export function forecast(data: Dataset, b: Heads, arm: ResponseArm) {
  if (
    !['response', 'isotropic', 'plain', 'frozen'].includes(arm) ||
    ![b.fast, b.slow, b.spatial, b.shape].every((v) => v?.length === width + 1 && v.every(Number.isFinite))
  )
    throw Error('Invalid response parameters')
  const predicted = data.sources.map((s) => predict(s, b, arm))
  function run(time: number) {
    const t = (time - data.start) / day
    if (!Number.isInteger(t) || time < data.start || time > data.end) throw Error('Unknown response issue')
    const p = data.background.slice()
    let sum = quiet,
      peak = 0,
      leader = -1
    for (const j of data.days[t].active) {
      const s = data.sources[j],
        f = predicted[j],
        u = t - s.from
      const rate = f.fast * s.fast[u] + f.slow * s.slow[u]
      if (rate > peak) {
        leader = j
        peak = rate
      }
      sum += rate
      for (let l = 0; l < s.ids.length; l++) p[s.ids[l]] += rate * f.k[l]
    }
    for (let i = 0; i < p.length; i++) p[i] /= sum
    return { p, leader, background: quiet / sum, active: data.days[t].active.length }
  }
  return { map: (time: number) => run(time).p, run }
}

export function responseReplays(
  cells: Cells,
  base: Float64Array,
  fit: Fit,
  history: LearningEvent[],
  events: LearningEvent[],
  end: number,
  model: ResponseModel,
) {
  if (model.through !== 2023 || fit.fit.years[1] !== 2023) throw Error('Expected a through-2023 model')
  const data = prepare(cells, base, fit, history, events, firstIssue, end)
  return (arm: ResponseArm) => {
    const b = model.models[arm === 'frozen' ? 'response' : arm]
    const { run, map } = forecast(data, b, arm)
    return {
      map,
      detail(time: number) {
        const { leader, background, active } = run(time)
        const geometry = {
          rates: new Float64Array(fit.patches.length),
          theta: new Float64Array(6 * fit.patches.length),
        }
        const s = data.sources[leader]
        const strength = s ? predict(s, b, arm).strength : 0
        if (strength)
          for (const { j, theta } of data.cloud.source(s.i).steps)
            for (let k = 0; k < 6; k++) geometry.theta[6 * j + k] = strength * theta[k]
        return { geometry, source: s?.e ?? null, background, strength, active }
      },
    }
  }
}
