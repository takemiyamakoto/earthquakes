// Runs the first-week design away from the page.
import { circle, raised, review, type Review } from './ahead.ts'
import type { Ahead } from './ahead.worker.ts'
import { FirstWeek, type FirstWeekModel } from './first-week.ts'
import { Forecaster, hotspots, type OutlookModel, type Shock } from './outlook.ts'

export type Ask =
  | { kind: 'start'; model: FirstWeekModel; bytes: Uint8Array; live: OutlookModel }
  | { kind: 'forests'; days: number; bytes: Uint8Array }
  /** Everything of M4.0+ since a time that the stored record covers. */
  | { kind: 'known'; fresh: Shock[]; since: number }
  | { kind: 'at'; now: number; days: number; bunch: number }
  | { kind: 'review'; now: number; days: number }
export type Answer = { id: number; result?: Ahead | Review; error?: string }

let engine: FirstWeek
let known: Shock[] = []
// The size of the largest is read off the live model's table of sizes.
let as: Pick<Forecaster, 'at' | 'cells' | 'model'>

function answer(ask: Ask): Ahead | Review | undefined {
  if (ask.kind === 'start') {
    engine = new FirstWeek(ask.model, ask.bytes)
    known = engine.later
    as = { cells: engine.cells, model: ask.live, at: (issue, _, days) => engine.at(issue, days, { use: 'review' }) }
  } else if (ask.kind === 'forests') {
    if (!engine.ready(ask.days)) engine.add(ask.days, ask.bytes)
  } else if (ask.kind === 'known') {
    known = [...engine.later.filter((e) => e.time < ask.since), ...ask.fresh.filter((e) => e.time >= ask.since)]
    engine.tell(known)
  } else if (ask.kind === 'at') {
    const outlook = engine.at(ask.now, ask.days)
    const total = (list: Float64Array) => list.reduce((a, b) => a + b, 0)
    return {
      outlook,
      spots: hotspots(engine.cells, outlook, circle, 8),
      raised: raised(engine.cells, outlook, circle, 5),
      largest: Forecaster.prototype.largest.call(as as Forecaster, total(outlook.rate), total(outlook.usual), ask.bunch),
    }
  } else return review(as, known, ask.now, ask.days)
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
