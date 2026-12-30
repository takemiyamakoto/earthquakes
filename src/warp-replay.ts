// Both displayed arms and the offline score call the same snapshot.
// No observed depths from the replay enter this function.
import { gateReplay } from './gate-replay.ts'
import { day } from './feed.ts'
import { firstIssue } from './learning.ts'
import { end } from './novel-replay.ts'
import { small } from './novel-small.ts'
import { movement } from './deform.ts'
import { move, warpField } from './warp-field.ts'
import { maps, columnsOf, cutoff, validate, type MotionRule } from './warp-maps.ts'

export type WarpModel = { model: MotionRule & { through: number; n: number } }
type Input = { rule: WarpModel; errors: ArrayBuffer }
export function warpReplay(...args: [...Parameters<typeof gateReplay>, Input]) {
  const [cells, base, fit, catalog, model, bytes, prior, clean, adjustment, support, gate, input] = args
  const b = input.rule.model
  validate(b)
  if (b.through !== 2023 || b.n !== 9857) throw Error('Invalid movement training window')
  const history = new Float32Array(support.history),
    reporting = new Float32Array(clean.reporting)
  if (history.some((v, i) => i % 12 < 4 && v < 0) || reporting.some((v, i) => i % 10 >= 8 && v < 0))
    throw Error('Invalid earlier count')
  const priorReplay = gateReplay(
    cells,
    base,
    fit,
    catalog,
    model,
    bytes,
    prior,
    clean,
    adjustment,
    support,
    gate,
  )
  const reports = [
    ...catalog.filter((e) => e.time >= firstIssue - 91 * day && e.time < end),
    ...small(bytes),
  ].sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  const field = warpField(cells, fit, reports, firstIssue, {
    history,
    reporting,
    quality: new Float32Array(gate.quality),
    errors: new Float32Array(input.errors),
  })
  function snapshot(time: number, fixed = false) {
    const old = priorReplay.snapshot(time)
    const q = old.other,
      cut = cutoff(q)
    const { modes, since } = field(time)
    const columns = columnsOf(modes)
    const { full, historical } = maps(q, columns, b, cut)
    const geometry = move(modes, fixed ? Array(12).fill(0) : b.weights)
    const peak = fit.patches.reduce((v, p, i) => Math.max(v, movement(p, geometry.theta, i)), 0)
    return {
      p: fixed ? q : full,
      other: fixed ? full : q,
      since,
      geometry,
      peak,
      seen: old.seen,
      smaller: old.smaller,
      checksForScore: () => ({
        historical,
        withoutErrors: maps(q, columns, { ...b, weights: [0, 0, ...b.weights.slice(2)] }, cut).full,
      }),
      previous: () => ({
        gate: old.p,
        geometry: old.geometry,
        peak: old.peak,
        originalFixed: old.previous().originalFixed,
      }),
    }
  }
  return { snapshot }
}
