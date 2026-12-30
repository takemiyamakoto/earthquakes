// What a forecast says about places, in numbers and plain words. The model is
// in outlook.ts, which the 2027 tests froze. This file only reads its answers,
// so the page, its worker and the tests can share it.
import { count, R, xyz } from './catalog.ts'
import { day, near, type Report } from './feed.ts'
import { arrivals, chance, hotspots, type Cells, type Forecaster, type Outlook, type Spot } from './outlook.ts'
import { displayPlace } from './place.ts'

/** Radius of the listed circles in km. */
export const circle = 300

/** Whole percents, with honest ends. */
export function percent(p: number) {
  if (p > 0.99) return 'over 99%'
  if (p >= 0.0995) return Math.round(100 * p) + '%'
  if (p >= 0.001) return (100 * p).toFixed(1) + '%'
  return 'under 0.1%'
}
export const plural = (n: number, unit: string) => count(n) + ' ' + unit + (n === 1 ? '' : 's')
export function wait(inDays: number) {
  if (inDays < 1 / 24) return plural(Math.max(1, Math.round(inDays * 1440)), 'minute')
  if (inDays < 2) return plural(Math.round(inDays * 24), 'hour')
  if (inDays < 60) return plural(Math.round(inDays), 'day')
  if (inDays < 730) return plural(Math.round(inDays / 30.4), 'month')
  return plural(Math.round(inDays / 365.25), 'year')
}
/** A chance against its quiet level. Both are chances: "2.2× the usual count"
 * beside 98% and 95% would read as an error. */
export const change = (quiet: number, ratio: number) => (ratio >= 1.5 ? `Up from ${percent(quiet)} when quiet` : `Near its quiet level of ${percent(quiet)}`)

/** Name a circle after the recorded earthquake closest to its center. */
export function label(spot: { lat: number; lon: number }, known: Report[]) {
  const c = xyz(spot.lat, spot.lon)
  let best = '',
    most = -2
  for (const e of known) {
    if (!e.place) continue
    const p = xyz(e.lat, e.lon)
    const d = p[0] * c[0] + p[1] * c[1] + p[2] * c[2]
    if (d > most) [best, most] = [e.place, d]
  }
  return displayPlace(near(best))
}

/** The busiest cells that together hold `part` of all expected events. */
export function busiest(f: Outlook, part: number) {
  const order = Array.from(f.rate.keys()).sort((a, b) => f.rate[b] - f.rate[a])
  const goal = part * f.rate.reduce((a, b) => a + b, 0)
  let sum = 0,
    n = 0
  while (sum < goal && n < order.length) sum += f.rate[order[n++]]
  return order.slice(0, n)
}

/** Circles where recent activity lifts the expected count most above its quiet
 * level, most first. They never overlap, and each expects at least `least`
 * times its quiet level. `known` circles win over new ones that overlap them,
 * so both pages call a place by one name. */
export function raised(cells: Cells, f: Outlook, km: number, n: number, known: Spot[] = [], least = 1.5): Spot[] {
  const extra = f.rate.map((v, i) => Math.max(0, v - f.usual[i]))
  const out: Spot[] = []
  for (const spot of [...known, ...hotspots(cells, { ...f, rate: extra }, km, 3 * n)]) {
    if (out.some((s) => distance(s, spot) < 2 * km)) continue
    let expected = 0
    cells.near(spot.lat, spot.lon, km, (i) => (expected += f.rate[i]))
    if (expected >= least * spot.usual) out.push({ ...spot, expected })
  }
  return out.sort((a, b) => b.expected - b.usual - (a.expected - a.usual)).slice(0, n)
}
type Place = { lat: number; lon: number }
export function distance(a: Place, b: Place) {
  const [p, q] = [xyz(a.lat, a.lon), xyz(b.lat, b.lon)]
  return 2 * R * Math.asin(Math.min(1, Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) / 2))
}
/** What was recorded in a circle lately. It says nothing about causes. */
export function around(spot: Place, known: Report[], now: number, km = circle) {
  const list = known.filter((e) => e.mag >= 5 && e.time <= now && e.time > now - 365 && distance(e, spot) <= km)
  const month = list.filter((e) => e.time > now - 30)
  const top = (from: Report[]) => from.reduce<Report | undefined>((a, b) => (a && a.mag >= b.mag ? a : b), undefined)
  if (month.length) {
    const largest = top(month)!
    return month.length === 1
      ? `M${largest.mag.toFixed(1)} recorded there ${wait(now - largest.time)} ago.`
      : `${month.length} of M5+ recorded there in 30 days, up to M${largest.mag.toFixed(1)}.`
  }
  const largest = top(list)
  return largest ? `None of M5+ there in 30 days. M${largest.mag.toFixed(1)} struck ${wait(now - largest.time)} ago.` : 'None of M5+ recorded there in a year.'
}
/** Chance of one or more in a circle, now and at its quiet level. */
export function odds(s: Spot, share: number, bunch: number) {
  const of = (expected: number) => chance(arrivals(expected, s.usual, share, bunch))
  return { now: of(s.expected), quiet: of(s.usual) }
}

/** Ask USGS for the past month even where bundled records reach further.
 * Its copy has place names and later corrections. */
export const overlap = (end: number, now: number) => Math.min(end, now - 31)
export const join = <T extends { time: number }>(bundled: T[], fresh: T[], since: number) => [...bundled.filter((e) => e.time < since), ...fresh.filter((e) => e.time >= since)]

/** Compare a finished forecast with what was then recorded. */
export function review(forecaster: Pick<Forecaster, 'at' | 'cells' | 'model'>, known: Pick<Report, 'time' | 'lat' | 'lon' | 'mag'>[], now: number, span: number) {
  const issue = now - span
  const f = forecaster.at(issue, known, span)
  const shaded = new Set(busiest(f, 0.9))
  const later = known.filter((e) => e.time >= issue && e.time < now && e.mag >= forecaster.model.minimum_magnitude)
  return {
    expected: f.rate.reduce((a, b) => a + b, 0),
    recorded: later.length,
    inside: later.filter((e) => shaded.has(forecaster.cells.index(e.lat, e.lon))).length,
    area: shaded.size / forecaster.cells.n,
  }
}
export type Review = ReturnType<typeof review>
export const date = (time: number) => new Date(time * day).toLocaleDateString('en-US', { dateStyle: 'medium', timeZone: 'UTC' })
