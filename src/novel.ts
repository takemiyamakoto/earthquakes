// A time-varying field of all fitted sheets, including those far from
// yesterday's M4.8+ reports. The forecast is always issued before labels.
import { day } from './feed.ts'
import type { Cells } from './outlook.ts'
import type { Fit } from './subsurface.ts'
import { type LearningEvent, limit } from './learning-data.ts'
import { type Heads, type Source, predict, quiet } from './response.ts'
import { field, type Direction, displacement, scale } from './novel-geometry.ts'
export const stride = 14
export const width = 36
export interface WindowData {
  start: number
  end: number
  background: Float64Array
  sources: Source[]
  days: { active: number[]; observed: number[] }[]
}
export type Rule = { history: number[]; activity: number[]; shape: number[] }
export interface NovelModel {
  through: number
  response: Heads
  rules: Record<'novel' | 'rigid' | 'largeOnly', Rule>
}
const clip = (x: number, v: number) => Math.max(-v, Math.min(v, x))
export const month = (time: number) => {
  const t = new Date(time)
  return t.getUTCFullYear() * 12 + t.getUTCMonth()
}
// Count distinct occupied months separately for M4.0–<4.8 and M4.8+.
// Forward only. Each subset's input must be sorted by origin time.
export function occupancy(cells: Cells, events: LearningEvent[], start: number, end: number) {
  const counts = new Float64Array(2 * cells.n)
  const seen = new Int32Array(counts.length)
  let previous = -Infinity
  for (const e of events) {
    if (e.time < start || e.time >= end) continue
    if (e.time < previous || !(e.mag >= 4 && Number.isFinite(e.mag))) throw Error('Invalid history')
    previous = e.time
    const i = cells.index(e.lat, e.lon) + (e.mag < 4.8 ? cells.n : 0)
    const m = month(e.time)
    if (seen[i] !== m) counts[i]++
    seen[i] = m
  }
  return counts
}
function intensity(cells: Cells, events: LearningEvent[], start: number, end: number) {
  const days: number[][] = Array.from({ length: (end - start) / day + 1 }, () => [])
  const sources = []
  for (const e of events) {
    if (e.time < start - 90 * day || e.time >= end || e.mag >= 4.8) continue
    if (!Number.isSafeInteger(e.time) || !(e.mag >= 4 && Math.abs(e.lat) <= 90 && Math.abs(e.lon) <= 180))
      throw Error('Invalid smaller trigger')
    const own = cells.index(e.lat, e.lon)
    const ids: number[] = [], k: number[] = []
    let mass = 0
    cells.near(e.lat, e.lon, Math.max(155, 1.8 * cells.km), (i, _dx, _dy, r) => {
      const w = (1 + (r / 29) ** 2) ** -1.75 * (i === own ? 1.6 : 1)
      mass += w
      ids.push(i)
      k.push(w)
    })
    const age = (e.time - start) / day
    const from = Math.floor(age) + 1
    const j = sources.length
    const rate = 0.017 * 10 ** (0.78 * (e.mag - 4.8))
    for (let t = Math.max(0, from); t < Math.min(from + 90, days.length); t++) days[t].push(j)
    sources.push({ ids, k: k.map((x) => x / mass), age, rate, own, high: e.mag >= 4.5 })
  }
  return { days, sources }
}
const total = (v: Float64Array) => v.reduce((s, x) => s + x, 0)
export function design(
  cells: Cells, fit: Fit, data: WindowData, earlier: Float64Array, events: LearningEvent[],
  heads: Heads, largeOnly = false,
) {
  const { start, end, days, background, sources } = data
  const n = cells.n
  if (end > limit || end < start || start % day || end % day || fit.fit.years[1] >= new Date(start).getUTCFullYear() ||
      earlier.length !== 2 * n || background.length !== n || Math.abs(total(background) - quiet) > 1e-6 ||
      events.some((e, i) => !Number.isSafeInteger(e.time) || e.time >= end || (i && events[i-1].time > e.time)))
    throw Error('Invalid field inputs')
  const catalog = largeOnly ? events.filter((e) => e.mag >= 4.8) : events
  const small = intensity(cells, catalog, start, end)
  const large = sources.map((s) => predict(s, heads, 'frozen'))
  const grid = field(cells, fit)
  const base = Float64Array.from(background, (x) => x / quiet)
  const a = earlier.slice(0, n), b = largeOnly ? new Float64Array(n) : earlier.slice(n)
  const sumA = total(a), sumB = total(b)
  const stat = new Float64Array(n * 12)
  const errorA = new Float64Array(n), errorB = errorA.slice()
  for (let i = 0; i < n; i++) {
    const mu = base[i], row = 12 * i
    const rate = clip(Math.log(n * mu), 5)
    const mass = grid.mass[i], support = mass / (mass + 1 / n)
    const relative = support * clip(Math.log((mass + 1 / n) / (mu + 1 / n)), 3)
    const deep = support * Math.min(3, grid.depth[i] / 130)
    const ca = a[i], cb = b[i], ea = mu * sumA, eb = mu * sumB
    const ra = Math.log((ca + 2) / (ea + 2)), rb = Math.log((cb + 3) / (eb + 3))
    stat[row] = rate / 2
    stat[row + 1] = Math.max(0, rate - 2)
    stat[row + 2] = Math.min(0, rate)
    stat[row + 3] = clip(ra, 3)
    stat[row + 4] = clip(rb, 3)
    stat[row + 5] = Number(!ca)
    stat[row + 6] = Number(!cb && !largeOnly)
    stat[row + 7] = support
    stat[row + 8] = deep
    stat[row + 9] = support * Math.min(3, grid.scatter[i] / 65)
    stat[row + 10] = relative
    stat[row + 11] = relative * deep
    errorA[i] = clip((ca - ea) / Math.sqrt(ea + 1), 3)
    errorB[i] = clip((cb - eb) / Math.sqrt(eb + 2), 3)
  }
  const fixed = [grid.direction(errorA), grid.direction(errorB)]
  // Last two directions transport earlier occupancy innovations through
  // shared sheets. Subtract predicted counts also where no report arrived.
  let period = -1, dirs: Direction[] = []
  function geometry(t: number) {
    const k = Math.floor(t / stride) * stride
    if (period === k) return dirs
    period = k
    const at = start + k * day
    const counts = occupancy(cells, catalog, at - 365 * day, at)
    const x = counts.subarray(0, n), y = counts.subarray(n)
    const sx = total(x), sy = total(y)
    for (let i = 0; i < n; i++) {
      x[i] = clip((x[i] - base[i] * sx) / Math.sqrt(1 + base[i] * sx), 3)
      y[i] = clip((y[i] - base[i] * sy) / Math.sqrt(1 + base[i] * sy), 3)
    }
    dirs = [...fixed, grid.direction(x), grid.direction(y)]
    return dirs
  }
  const seen = new Set<number>()
  let prev = -2
  function frame(t: number) {
    if (!Number.isInteger(t) || t < 0 || t >= days.length) throw Error('Invalid daily field')
    const now = start + t * day, m = month(now)
    if (prev !== t - 1 || t === 0 || month(now - day) !== m) {
      seen.clear()
      for (let s = t - 1; s >= 0 && month(start + s * day) === m; s--)
        for (const i of days[s].observed) seen.add(i)
    } else for (const i of days[t - 1].observed) seen.add(i)
    prev = t
    const directions = geometry(t)
    const r = background.slice()
    const fast = new Float64Array(n), low = new Float64Array(n), local = new Float64Array(n)
    const sub = new Float64Array(n), subFast = new Float64Array(n)
    for (const j of days[t].active) {
      const s = sources[j], v = large[j], u = t - s.from
      const f = s.fast[u] * v.fast, b = s.slow[u] * v.slow
      for (let l = 0; l < s.ids.length; l++) {
        const i = s.ids[l]
        r[i] += (f + b) * v.k[l]
        fast[i] += f * v.k[l]
      }
    }
    for (const j of small.days[t]) {
      const s = small.sources[j], age = t - s.age
      const val = s.rate / (age + 0.1) ** 1.15
      for (let l = 0; l < s.ids.length; l++) {
        const i = s.ids[l], x = val * s.k[l]
        sub[i] += x
        if (age < 2) subFast[i] += x
        if (!s.high) low[i] += x
        if (i === s.own) local[i] += x
        r[i] += x
      }
    }
    function features(i: number, row: Float64Array) {
      const g = background[i], x = r[i], recent = 1 - g / x
      const trig = Math.max(0, x - sub[i] - g)
      for (let k = 0; k < 12; k++) row[k] = stat[12 * i + k]
      row[12] = recent
      row[13] = sub[i] / x
      row[14] = fast[i] / x
      row[15] = low[i] / x
      row[16] = local[i] / x
      row[17] = subFast[i] / x
      row[18] = Math.log1p(trig / g) / 3
      row[19] = Math.log1p(sub[i] / g) / 3
      row[20] = Math.min(3, Math.log1p(x / 0.025))
      row[21] = Number(seen.has(i))
      row[22] = recent * row[0]
      row[23] = row[18] * row[19] / 3
      for (let j = 0; j < directions.length; j++) {
        const v = directions[j].projected
        for (let k = 0; k < 3; k++) row[24 + 3 * j + k] = scale * v[3 * i + k]
      }
    }
    return { t, r, seen, directions, features, observed: days[t].observed }
  }
  return { frame, n, background, days }
}

export type Frame = ReturnType<ReturnType<typeof design>['frame']>
export function issue(f: Frame, rule: Rule, freeze = false, firstOnly = false) {
  const p = new Float64Array(f.r.length)
  const x = new Float64Array(width)
  const b = [...rule.history, ...rule.activity, ...(freeze ? [] : rule.shape)]
  let sum = 0
  for (let i = 0; i < p.length; i++) {
    if (firstOnly && f.seen.has(i)) continue
    f.features(i, x)
    let score = 0
    for (let k = 0; k < b.length; k++) score += x[k] * b[k]
    sum += p[i] = f.r[i] * Math.exp(clip(score, 5))
  }
  if (!(sum > 0 && Number.isFinite(sum))) throw Error('Invalid field probability')
  for (let i = 0; i < p.length; i++) p[i] /= sum
  return p
}
export function shape(f: Frame, b: Rule) {
  return displacement(f.directions, b.shape)
}
