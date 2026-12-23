// What the Forecast page and the notice on the main page share. Nothing here
// touches the page, so a worker can use it too.
import { xyz } from './catalog.ts'
import { near, type Report } from './feed.ts'
import { arrivals, chance, type Spot } from './outlook.ts'

/** Radius in km of the circles that both list. */
export const circle = 300

/** Whole percents, with honest ends. */
export function percent(p: number) {
  if (p > 0.99) return 'over 99%'
  if (p >= 0.0995) return Math.round(100 * p) + '%'
  if (p >= 0.001) return (100 * p).toFixed(1) + '%'
  return 'under 0.1%'
}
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
  return near(best) || Math.abs(spot.lat).toFixed(1) + '°' + (spot.lat < 0 ? 'S' : 'N')
}

/** Ask USGS for the past month even where bundled records reach further.
 * Its copy has place names and later corrections. */
export const overlap = (end: number, now: number) => Math.min(end, now - 31)
export const join = (bundled: Report[], fresh: Report[], since: number) => [...bundled.filter((e) => e.time < since), ...fresh.filter((e) => e.time >= since)]


/** A circle whose stated chance is high enough to name on the main page. */
export interface Raised {
  name: string
  lat: number
  lon: number
  /** Chance of one or more M5+ earthquakes, now and at the quiet level. */
  chance: number
  usual: number
}
/** The circles at or above `limit`, highest first. Only M5+ has a record good
 * enough for this: chances of M6+ stated above a half came true too seldom. */
export function raised(spots: Spot[], limit: number, bunch: number, name: (s: Spot) => string): Raised[] {
  const odds = (expected: number, usual: number) => chance(arrivals(expected, usual, 1, bunch))
  return spots
    .map((s) => ({ name: name(s), lat: s.lat, lon: s.lon, chance: odds(s.expected, s.usual), usual: odds(s.usual, s.usual) }))
    .filter((s) => s.chance >= limit)
    .sort((a, b) => b.chance - a.chance)
}
/** What followed such places before, from scripts/notice.mjs. */
export interface Past {
  days: number
  limit: number
  from: number
  weeks: number
  weeks_named: number
  named: number
  /** How many had an M5+ within the week. */
  came: number
  /** How many had an M6+ in the month before. */
  followed: number
  /** Large earthquakes, and those inside a place named that week. */
  large: { magnitude: number; recorded: number; named: number }[]
}
