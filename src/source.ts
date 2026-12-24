// One forecast shared by the Explorer and the Forecast page. It joins recent
// USGS earthquakes to the bundled catalog and hands them to the worker.
import { join, overlap, type Review } from './ahead.ts'
import type { Ahead, Answer, Ask } from './ahead.worker.ts'
import type { Quake } from './catalog.ts'
import { day, latest, reports, type Report } from './feed.ts'
import { Cells, type OutlookModel } from './outlook.ts'
import { get } from './overlays.ts'

const refresh = 5 * 60_000

export interface Source {
  model: OutlookModel
  cells: Cells
  /** Everything recorded, oldest first, for names and lists. */
  known: Report[]
  /** Issue time in days since 1970. */
  now: number
  /** Undefined until USGS has answered or failed. */
  online?: boolean
  bunch(days: number): number
  /** Share of M5+ earthquakes at or above a listed magnitude. */
  larger(magnitude: number): number
  at(days: number): Promise<Ahead>
  review(days: number): Promise<Review>
  update(): Promise<void>
  /** Hear about every update. Returns a way to stop. */
  listen(heard: () => void): () => void
}

function helper() {
  const worker = new Worker(new URL('./ahead.worker.ts', import.meta.url), { type: 'module' })
  const waiting = new Map<number, { done: (value: never) => void; fail: (error: Error) => void }>()
  let id = 0
  worker.onmessage = ({ data }: MessageEvent<Answer>) => {
    const call = waiting.get(data.id)
    waiting.delete(data.id)
    if (data.error !== undefined) call?.fail(new Error(data.error))
    else call?.done(data.result as never)
  }
  worker.onerror = (e) => {
    for (const { fail } of waiting.values()) fail(new Error(e.message || 'The forecast worker failed'))
    waiting.clear()
  }
  return <T>(ask: Ask) =>
    new Promise<T>((done, fail) => {
      waiting.set(++id, { done, fail })
      worker.postMessage({ ...ask, id })
    })
}

async function open(events: Quake[], recentUrl: string): Promise<Source> {
  const [model, replay, bytes, year] = await Promise.all([
    get<OutlookModel>('outlook-model.json'),
    get<{ horizons: { days: number; bunch: number }[] }>('outlook-replay.json'),
    fetch('./data/outlook-maps.bin').then(async (r) => {
      if (!r.ok) throw new Error('outlook-maps.bin ' + r.status)
      return new Uint8Array(await r.arrayBuffer())
    }),
    fetch(recentUrl).then((r) => r.text()),
  ])
  const bundled: Report[] = [
    ...events.map((e) => ({ time: Date.parse(e.time) / day, lat: e.lat, lon: e.lon, mag: e.mag, id: e.id, place: e.place })),
    ...reports(year),
  ]
  const end = Date.parse(model.trained_through) / day
  const ask = helper()
  // The model reads nothing smaller, so the worker does not need the rest.
  const counted = (list: Report[]) => list.filter((e) => e.mag >= model.minimum_magnitude).map(({ time, lat, lon, mag }) => ({ time, lat, lon, mag }))
  await ask({ kind: 'start', model, bytes, shocks: counted(bundled) })
  const heard = new Set<() => void>()
  let held = new Map<string, Promise<unknown>>()
  const once = <T>(key: string, make: () => Promise<T>) => {
    if (!held.has(key)) held.set(key, make())
    return held.get(key) as Promise<T>
  }
  let timer = 0
  let busy: Promise<void> | undefined
  async function renew() {
    clearTimeout(timer)
    try {
      const time = Date.now() / day
      const since = overlap(end, time)
      const fresh = await latest(new Date(since * day).toISOString(), model.minimum_magnitude)
      await ask({ kind: 'known', fresh: counted(fresh), since })
      source.known = join(bundled, fresh, since)
      source.now = time
      source.online = true
    } catch (error) {
      console.warn(error)
      // Never pass off an old catalog as today's. Keep the last good hour.
      if (!source.online || Date.now() / day - source.now > 1 / 24) source.online = false
    }
    held = new Map()
    heard.forEach((tell) => tell())
    if (!document.hidden) timer = window.setTimeout(source.update, refresh)
  }
  const source: Source = {
    model,
    cells: new Cells(model.bands),
    known: bundled,
    now: end,
    bunch: (days) => replay.horizons.find((h) => h.days === days)!.bunch,
    larger: (magnitude) => model.sizes.find((s) => s.magnitude === magnitude)!.share,
    at: (days) => once('at' + days, () => ask<Ahead>({ kind: 'at', now: source.now, days, bunch: source.bunch(days) })),
    review: (days) => once('review' + days, () => ask<Review>({ kind: 'review', now: source.now, days })),
    update: () => (busy ??= renew().finally(() => (busy = undefined))),
    listen(tell) {
      heard.add(tell)
      return () => heard.delete(tell)
    },
  }
  document.addEventListener('visibilitychange', () => {
    clearTimeout(timer)
    if (!document.hidden) timer = window.setTimeout(source.update, Math.max(0, source.now * day + refresh - Date.now()))
  })
  await source.update()
  return source
}
let opened: Promise<Source> | undefined
/** Opens on first use. A failed start can be tried again. */
export const source = (events: Quake[], recentUrl: string) =>
  (opened ??= open(events, recentUrl).catch((error) => {
    opened = undefined
    throw error
  }))
