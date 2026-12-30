// The past week of earthquakes from the USGS summary feed, checked every
// minute. The parser in feed.ts drops depth on arrival, because the 2027 test
// scores depths that nobody here may see before it runs. Do not add a second
// parser, and do not link to USGS event pages from here: they show depth.
import { xyz } from './catalog.ts'
import { day, reports } from './feed.ts'
import { displayPlace } from './place.ts'
import type { Live } from './pulses.ts'

export const source = 'https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/2.5_week.csv'
export const minute = 60_000

/** Newest first. */
export const recent = (csv: string): Live[] =>
  reports(csv)
    .map((e) => ({ id: e.id, point: xyz(e.lat, e.lon), mag: e.mag, time: Math.round(e.time * day), place: displayPlace(e.place) || 'Unnamed place' }))
    .reverse()

/** Earthquakes that an earlier answer did not have. The first answer is not news. */
export function arrivals(before: Live[] | undefined, after: Live[]) {
  if (!before) return []
  const known = new Set(before.map((e) => e.id))
  return after.filter((e) => !known.has(e.id))
}

/** Short ages for lists that keep ticking. */
export function ago(ms: number) {
  const m = Math.max(0, Math.floor(ms / minute))
  if (m < 1) return 'just now'
  if (m < 60) return m + ' min ago'
  if (m < 48 * 60) return Math.floor(m / 60) + ' h ago'
  return Math.floor(m / 1440) + ' days ago'
}

export interface News {
  list: Live[]
  added: Live[]
  /** When USGS last answered, or 0 before it has. */
  at: number
  online: boolean
}
/** Ask now and every minute, except while the page is hidden. */
export function watch(tell: (news: News) => void) {
  let list: Live[] | undefined,
    at = 0,
    timer = 0,
    asking = false
  async function ask() {
    if (asking) return
    asking = true
    clearTimeout(timer)
    let added: Live[] = [],
      online = true
    try {
      const reply = await fetch(source, { signal: AbortSignal.timeout(20_000) })
      if (!reply.ok) throw new Error('USGS answered ' + reply.status)
      const next = recent(await reply.text())
      added = arrivals(list, next)
      list = next
      at = Date.now()
    } catch (error) {
      console.warn(error)
      online = false
    }
    asking = false
    tell({ list: list ?? [], added, at, online })
    if (!document.hidden) timer = window.setTimeout(ask, minute)
  }
  document.addEventListener('visibilitychange', () => {
    clearTimeout(timer)
    if (!document.hidden) timer = window.setTimeout(ask, Math.max(0, at + minute - Date.now()))
  })
  ask()
  return ask
}
