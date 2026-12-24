// The first-week design as an option on the Forecast page. It opens on demand,
// because it needs several megabytes and earthquakes down to M4.0.
import type { Review } from './ahead.ts'
import type { Ahead } from './ahead.worker.ts'
import { address, day, reports } from './feed.ts'
import type { FirstWeekModel } from './first-week.ts'
import type { Answer, Ask } from './first-week.worker.ts'
import type { Shock } from './outlook.ts'
import { get } from './overlays.ts'
import type { Source } from './source.ts'

const smallest = 4
/** USGS returns at most 20,000 rows. A year holds up to 18,300 of M4.0+. */
const most = 150
/** Days that USGS may still revise, asked for anew each time. */
const settling = 31

export interface Experiment {
  at(days: number): Promise<Ahead>
  review(days: number): Promise<Review>
}

async function file(name: string) {
  const r = await fetch('./data/' + name)
  if (!r.ok) throw new Error(name + ' ' + r.status)
  return new Uint8Array(await r.arrayBuffer())
}

/** Spans of at most `most` days that cover a stretch of time. */
export function pieces(from: number, to: number) {
  const out: [number, number][] = []
  for (let a = from; a < to; a += most) out.push([a, Math.min(to, a + most)])
  return out
}

/** Every earthquake of M4.0+ between two times. feed.ts drops depth on arrival. */
async function small(from: number, to: number): Promise<Shock[]> {
  const iso = (time: number) => new Date(time * day).toISOString()
  const parts = pieces(from, to).map(async ([a, b]) => {
    const reply = await fetch(address(iso(a), smallest) + '&endtime=' + iso(b), { signal: AbortSignal.timeout(30_000) })
    if (!reply.ok) throw new Error('USGS answered ' + reply.status)
    return reports(await reply.text()).filter((e) => e.time >= a && e.time < b)
  })
  return (await Promise.all(parts)).flat().map(({ time, lat, lon, mag }) => ({ time, lat, lon, mag }))
}

function helper() {
  const worker = new Worker(new URL('./first-week.worker.ts', import.meta.url), { type: 'module' })
  const waiting = new Map<number, { done: (value: never) => void; fail: (error: Error) => void }>()
  let id = 0
  worker.onmessage = ({ data }: MessageEvent<Answer>) => {
    const call = waiting.get(data.id)
    waiting.delete(data.id)
    if (data.error !== undefined) call?.fail(new Error(data.error))
    else call?.done(data.result as never)
  }
  worker.onerror = (e) => {
    for (const { fail } of waiting.values()) fail(new Error(e.message || 'The first-week worker failed'))
    waiting.clear()
  }
  return <T>(ask: Ask) =>
    new Promise<T>((done, fail) => {
      waiting.set(++id, { done, fail })
      worker.postMessage({ ...ask, id })
    })
}

async function open(feed: Source): Promise<Experiment> {
  const [model, bytes] = await Promise.all([get<FirstWeekModel>('first-week.json'), file('first-week.bin')])
  const ask = helper()
  await ask({ kind: 'start', model, bytes, live: feed.model })
  const forests = new Map<number, Promise<void>>()
  const ready = (days: number) => {
    if (!forests.has(days)) {
      const load = file(`first-week-${days}.bin`).then((bytes) => ask<void>({ kind: 'forests', days, bytes }))
      forests.set(days, load)
      // A failed download can be tried again.
      load.catch(() => forests.delete(days))
    }
    return forests.get(days)!
  }

  // Earthquakes too old for USGS to revise soon, and since when they count.
  let settled: Shock[] = [],
    until = Math.min(model.through, feed.now - settling)
  const since = until
  async function hear(now: number) {
    // Without an answer from USGS the stored record is all there is.
    if (!feed.online) return
    const fresh = await small(until, now)
    const edge = Math.max(until, now - settling)
    await ask({ kind: 'known', fresh: [...settled, ...fresh], since })
    settled = [...settled, ...fresh.filter((e) => e.time < edge)]
    until = edge
  }
  // One question of each kind per update of the page's own feed.
  let at = 0,
    held = new Map<string, Promise<unknown>>()
  const once = <T>(key: string, make: () => Promise<T>) => {
    if (!held.has(key)) {
      const mine = held
      const made = make()
      held.set(key, made)
      made.catch(() => mine.delete(key))
    }
    return held.get(key) as Promise<T>
  }
  const current = () => {
    if (feed.now !== at) [at, held] = [feed.now, new Map()]
    return at
  }
  return {
    async at(days) {
      const now = current()
      return once('at' + days, async () => {
        await Promise.all([ready(days), once('hear', () => hear(now))])
        return ask<Ahead>({ kind: 'at', now, days, bunch: feed.bunch(days) })
      })
    },
    async review(days) {
      const now = current()
      return once('review' + days, async () => {
        await Promise.all([ready(days), once('hear', () => hear(now))])
        return ask<Review>({ kind: 'review', now, days })
      })
    },
  }
}
let opened: Promise<Experiment> | undefined
/** Opens on first use. A failed start can be tried again. */
export const experiment = (feed: Source) =>
  (opened ??= open(feed).catch((error) => {
    opened = undefined
    throw error
  }))
