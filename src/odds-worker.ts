// Finds this week's raised odds away from the page, because it takes seconds.
// It asks the same questions as the Forecast page, of the same model and feed.
import { day, latest, reports, type Report } from './feed.ts'
import { circle, join, label, overlap, raised, type Raised, type Past } from './odds.ts'
import { Forecaster, hotspots, type OutlookModel } from './outlook.ts'

/** Full addresses, because a worker resolves short ones from its own folder. */
export interface Ask {
  data: string
  catalog: string
  recent: string
}
export type Answer = { list: Raised[]; record: Past; at: number } | { error: string }

const get = async (url: string) => {
  const reply = await fetch(url)
  if (!reply.ok) throw new Error(url + ' ' + reply.status)
  return reply
}
async function load({ data, catalog, recent }: Ask) {
  const [model, replay, record, bytes, ...tables] = await Promise.all([
    get(data + 'outlook-model.json').then((r) => r.json() as Promise<OutlookModel>),
    get(data + 'outlook-replay.json').then((r) => r.json() as Promise<{ horizons: { days: number; bunch: number }[] }>),
    get(data + 'notice.json').then((r) => r.json() as Promise<Past>),
    get(data + 'outlook-maps.bin').then(async (r) => new Uint8Array(await r.arrayBuffer())),
    get(catalog).then((r) => r.text()),
    get(recent).then((r) => r.text()),
  ])
  return {
    forecaster: new Forecaster(model, bytes),
    bundled: tables.flatMap(reports).filter((e) => e.mag >= model.minimum_magnitude) as Report[],
    bunch: replay.horizons.find((h) => h.days === record.days)!.bunch,
    record,
  }
}

let ready: ReturnType<typeof load> | undefined
onmessage = async ({ data: ask }: MessageEvent<Ask>) => {
  const answer = (a: Answer) => postMessage(a)
  try {
    const { forecaster, bundled, bunch, record } = await (ready ??= load(ask))
    const { cells, model } = forecaster
    const now = Date.now() / day
    const since = overlap(Date.parse(model.trained_through) / day, now)
    const known = join(bundled, await latest(new Date(since * day).toISOString(), model.minimum_magnitude), since)
    const spots = hotspots(cells, forecaster.at(now, known, record.days), circle, 8)
    answer({ list: raised(spots, record.limit, bunch, (s) => label(s, known)), record, at: now * day })
  } catch (error) {
    ready?.catch(() => (ready = undefined))
    answer({ error: String(error) })
  }
}
