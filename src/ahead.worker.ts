// Runs the frozen forecast away from the page, so animation never waits for it.
import { circle, join, raised, review, type Review } from './ahead.ts'
import { Forecaster, hotspots, type Outlook, type OutlookModel, type Shock, type Spot } from './outlook.ts'

export interface Ahead {
  outlook: Outlook
  /** The highest chances, and the places furthest above their quiet level. */
  spots: Spot[]
  raised: Spot[]
  /** The size that the largest tops half the time, if one is due. */
  largest?: number
}
export type Ask =
  | { kind: 'start'; model: OutlookModel; bytes: Uint8Array; shocks: Shock[] }
  | { kind: 'known'; fresh: Shock[]; since: number }
  | { kind: 'at'; now: number; days: number; bunch: number }
  | { kind: 'review'; now: number; days: number }
export type Answer = { id: number; result?: Ahead | Review; error?: string }

let forecaster: Forecaster
let bundled: Shock[] = [],
  known: Shock[] = []
// The forecaster remembers how far each earthquake reaches by object. Keeping
// the same object for the same earthquake makes every later issue fast.
let held = new Map<string, Shock>()

function answer(ask: Ask): Ahead | Review | undefined {
  if (ask.kind === 'start') {
    forecaster = new Forecaster(ask.model, ask.bytes)
    known = bundled = ask.shocks
  } else if (ask.kind === 'known') {
    const next = new Map<string, Shock>()
    const fresh = ask.fresh.map((e) => {
      const key = [e.time, e.lat, e.lon, e.mag].join()
      next.set(key, held.get(key) ?? e)
      return next.get(key)!
    })
    held = next
    known = join(bundled, fresh, ask.since)
  } else if (ask.kind === 'at') {
    const outlook = forecaster.at(ask.now, known, ask.days)
    const total = (list: Float64Array) => list.reduce((a, b) => a + b, 0)
    const spots = hotspots(forecaster.cells, outlook, circle, 8)
    return {
      outlook,
      spots,
      raised: raised(forecaster.cells, outlook, circle, 5, spots),
      largest: forecaster.largest(total(outlook.rate), total(outlook.usual), ask.bunch),
    }
  } else return review(forecaster, known, ask.now, ask.days)
}

self.onmessage = ({ data }: MessageEvent<Ask & { id: number }>) => {
  let reply: Answer
  try {
    reply = { id: data.id, result: answer(data) }
  } catch (error) {
    reply = { id: data.id, error: String(error) }
  }
  self.postMessage(reply)
}
