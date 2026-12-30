// The same chronological replay powers the archived study and the globe.
// A revision builds a new sequence in isolation, then replaces the old one.
import { Cells } from './outlook.ts'
import { firstIssue, replay, mask, type Seeds, type Shares, type Arm } from './learning.ts'
import { evolvingReplay, movement, week, type Geometry } from './deform.ts'
import type { ResponseModel, ResponseArm } from './response.ts'
import { responseView } from './response-view.ts'
import { interactionReplay } from './interaction-replay.ts'
import { supportReplay } from './support-replay.ts'
import { gateReplay } from './gate-replay.ts'
import { warpReplay } from './warp-replay.ts'
import type { Adjustment } from './clean-lift.ts'
import { cleanReplay, type CleanInput } from './clean-replay.ts'
import type { Rule, NovelModel } from './novel.ts'
import { novelReplay } from './novel-replay.ts'
import { spatialKernel } from './learning-geometry.ts'
import type { LearningEvent } from './learning-data.ts'
import type { Fit } from './subsurface.ts'
import { day } from './feed.ts'
export type Control = Exclude<ResponseArm, 'response'>
export type Variant = Arm | 'local' | 'flex' | ResponseArm | 'novel' | 'still'
type ResponsePair = ReturnType<typeof responseView>
type ResponseInputs = { type: 'response'; base: Float64Array; fit: Fit; model: ResponseModel }
export type Ask =
  | ResponseInputs
  | {
      type: 'novel'
      revision: number
      base: Float64Array
      fit: Fit
      model: NovelModel & { coupled: Rule }
      small: ArrayBuffer
      prior: ArrayBuffer
      clean?: CleanInput
      adjustment?: Adjustment
      support?: Parameters<typeof supportReplay>[9]
      gate?: Parameters<typeof gateReplay>[10]
      warp?: Parameters<typeof warpReplay>[11]
    }
  | { type: 'start'; seeds: Seeds; fit: Fit; catalog: LearningEvent[] }
  | { type: 'catchup'; id: number; events: LearningEvent[]; end: number; evolve?: boolean }
  | {
      type: 'map'
      id: number
      time: number
      arm: Variant
      control?: Control
      cell?: number
      eligible?: boolean
      refit?: boolean
      earlier?: boolean
    }
export interface Snapshot {
  type: 'map'
  id: number
  time: number
  arm: Variant
  control?: Control
  geometry?: Geometry
  response?: ReturnType<ResponsePair['response']['view']>['detail']
  novel?: {
    since: number
    smaller: number
    peak: number
    excluded?: number
    filtered?: boolean
    earlierGate?: boolean
  }
  activity?: number[]
  peak?: number[]
  selected: Uint8Array
  events: (LearningEvent & {
    hit: boolean
    rank: number
    first?: boolean
    shapeLog?: number
    otherRank?: number
  })[]
  trained: number
  shares?: Shares
  previous: { count: number; gain: number } | null
}
export type Answer =
  | Snapshot
  | { type: 'ready'; id: number; end: number; trend: number[] }
  | { type: 'error'; message: string; id?: number; revision?: number }
const cells = new Cells(240)
let model: ReturnType<typeof replay> | ReturnType<typeof evolvingReplay>
let peak: number[] | undefined
let inputs: ResponseInputs | undefined
let pair: ResponsePair | undefined
type EarlierMap = { originalFixed: Float64Array } & (
  { gate?: never } | { gate: Float64Array; geometry: Geometry; peak: number }
)
type ArchivedFrame = ReturnType<ReturnType<typeof novelReplay>['snapshot']> & {
  checks?: () => { refitted: Float64Array }
  previous?: () => EarlierMap
}
type FilteredField = { snapshot: (time: number, fixed: boolean) => ArchivedFrame }
let field: ReturnType<typeof novelReplay> | FilteredField | undefined
let filtered = false
let batches: LearningEvent[][]
let start: Extract<Ask, { type: 'start' }>
// Keep the ordinary daily replay light. Build the weekly fit on demand
// and reuse it when switching between its matched controls.
function train(inputs: LearningEvent[], end: number, evolve: boolean) {
  const { catalog, seeds, fit } = start
  const history = catalog.filter((e) => e.time < firstIssue)
  return evolve
    ? evolvingReplay(cells, seeds, fit, history, inputs, end)
    : replay(cells, seeds, spatialKernel(cells, fit), history, inputs, end)
}
function responses(): ResponsePair {
  if (!inputs) throw Error('Missing response model')
  const { base, fit, model: parameters } = inputs
  const history = start.catalog.filter((e) => e.time < firstIssue)
  return responseView(cells, base, fit, history, model.events, model.end, parameters)
}
function outcomes(
  arm: Variant,
  batch: LearningEvent[],
  p: Float64Array,
  other?: Float64Array,
  seen?: Set<number>,
) {
  const selected = mask(p)
  const otherArea = other && mask(other)
  function position(map: Float64Array, i: number) {
    let rank = 1
    for (let k = 0; k < map.length; k++) if (map[k] > map[i] || (map[k] === map[i] && k < i)) rank++
    return rank
  }
  const events = batch.map((e) => {
    const i = cells.index(e.lat, e.lon)
    const first = seen && !seen.has(i)
    seen?.add(i)
    const rank = position(p, i)
    const otherRank = other && otherArea && otherArea[i] !== selected[i] ? position(other, i) : undefined
    // Keep the sign of the comparison fixed when the reader switches maps.
    const shapeLog = other
      ? arm === 'response' || arm === 'flex' || arm === 'novel'
        ? Math.log(p[i] / other[i])
        : Math.log(other[i] / p[i])
      : undefined
    return { ...e, first, hit: !!selected[i], rank, shapeLog, otherRank }
  })
  return { selected, events }
}
function answer(data: Ask): Answer | undefined {
  if (data.type === 'novel') {
    const { base, fit, model, small, prior, clean, adjustment, support, gate, warp } = data
    const common = [cells, base, fit, start.catalog, model, small, prior] as const
    // If a new fit fails to initialize, never answer a queued map with the old fit.
    field = undefined
    filtered = !!clean
    if (warp) {
      if (!clean || !adjustment || !support || !gate) throw Error('Missing learned motion inputs')
      field = warpReplay(...common, clean, adjustment, support, gate, warp)
    } else if (gate) {
      if (!clean || !adjustment || !support) throw Error('Missing gated 3D inputs')
      field = gateReplay(...common, clean, adjustment, support, gate)
    } else if (support) {
      if (!clean || !adjustment) throw Error('Missing local support inputs')
      field = supportReplay(...common, clean, adjustment, support)
    } else if (clean && adjustment) field = interactionReplay(...common, clean, adjustment)
    else if (clean) field = cleanReplay(...common, clean)
    else field = novelReplay(...common)
    const end = Date.UTC(2026, 0)
    batches = Array.from({ length: (end - firstIssue) / day }, () => [])
    for (const e of start.catalog)
      if (e.time >= firstIssue && e.time < end) batches[Math.floor((e.time - firstIssue) / day)].push(e)
    for (const batch of batches) batch.sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
    return
  }
  if (data.type === 'response') {
    inputs = data
    pair = undefined
    return
  }
  if (data.type === 'start') {
    start = data
    field = undefined
    inputs = pair = undefined
    return
  }
  if (data.type === 'catchup') {
    const { catalog } = start
    const inputs = catalog.filter((e) => e.time >= firstIssue).concat(data.events)
    model = train(inputs, data.end, !!data.evolve)
    peak = undefined
    pair = undefined
    const trend = Array.from(model.states.values(), (state) => 1 / (1 + Math.exp(-state.learning.beta[3])))
    return { type: 'ready', id: data.id, end: data.end, trend }
  }
  const { time, id, arm } = data
  if (arm === 'novel' || arm === 'still') {
    const batch = batches?.[(time - firstIssue) / day]
    if (!field || !batch) throw Error('Adaptive field requires a 2024–25 issue')
    const frame: ArchivedFrame =
      'maps' in field ? field.snapshot(time, arm) : field.snapshot(time, arm === 'still')
    const { since, smaller, seen } = frame
    // 'still' identifies the comparison arm. The predecessor of learned
    // motion has its own moving fit, unlike the older fixed controls.
    const before = data.earlier ? frame.previous?.() : undefined
    const reference =
      before?.gate ?? before?.originalFixed ?? (data.refit ? frame.checks?.().refitted : undefined)
    const p = reference && arm === 'still' ? reference : frame.p
    const other = reference && arm === 'novel' ? reference : frame.other
    const earlierGate = arm === 'still' && before?.gate !== undefined
    const { geometry, peak } = earlierGate ? before : frame
    // Condition both maps on exactly the same cells, before reading today's
    // outcomes. The snapshot owns fresh maps, so time travel remains reversible.
    if (data.eligible && !filtered) {
      for (const map of [p, other]) {
        for (const i of seen) map[i] = 0
        const mass = map.reduce((sum, x) => sum + x, 0)
        if (!(mass > 0)) throw Error('No eligible cells')
        for (let i = 0; i < map.length; i++) map[i] /= mass
      }
    }
    const observations =
      filtered || data.eligible ? batch.filter((e) => !seen.has(cells.index(e.lat, e.lon))) : batch
    return {
      type: 'map',
      id,
      time,
      arm,
      geometry,
      novel: {
        since,
        smaller,
        peak,
        filtered,
        earlierGate,
        excluded: filtered || data.eligible ? seen.size : undefined,
      },
      // The same-day filter must not mutate the historical state used for the next issue.
      ...outcomes(arm, observations, p, other, new Set(seen)),
      activity: batches.map((events) => events.length),
      trained: 0,
      previous: null,
    }
  }
  const weekly = arm === 'flex' || arm === 'local'
  if (weekly && !('geometry' in model)) model = train(model.events, model.end, true)
  const responding = arm === 'response' || arm === 'plain' || arm === 'frozen' || arm === 'isotropic'
  const control = responding ? (arm === 'response' ? (data.control ?? 'plain') : arm) : undefined
  const learned = responding ? (pair ??= responses()) : undefined
  const active = learned && responding ? learned[arm] : undefined
  const shown = active?.view(time, data.cell)
  const geometry = weekly && 'geometry' in model ? model.geometry(time) : shown?.geometry
  if (weekly && !peak && 'geometry' in model) {
    peak = []
    for (let t = firstIssue; t <= model.end; t += week) {
      const { theta } = model.geometry(t)
      peak.push(start.fit.patches.reduce((m, p, j) => Math.max(m, movement(p, theta, j)), 0))
    }
  }
  const extended = 'geometry' in model ? model.frame(time) : undefined
  const frame = extended ?? model.frame(time)
  const both = extended?.issue
  const issue = responding ? frame.issue.learning : weekly ? both![arm] : frame.issue[arm]
  const p = shown?.p ?? issue.map()
  const other =
    learned && control
      ? learned[arm === 'response' ? control : 'response'].map(time)
      : weekly && both
        ? both[arm === 'flex' ? 'local' : 'flex'].map()
        : undefined
  let previous: Snapshot['previous'] = null
  if (arm === 'learning' && time > firstIssue) {
    const prior = model.frame(time - day)
    const gain = prior.cells.reduce(
      (s, i) => s + Math.log(prior.issue.learning.probability(i) / prior.issue.constant.probability(i)),
      0,
    )
    previous = { count: prior.cells.length, gain }
  }
  const trained = model.events.findIndex((e) => e.time >= time)
  return {
    type: 'map',
    id,
    time,
    arm,
    control,
    ...outcomes(arm, frame.events, p, other),
    geometry,
    response: shown?.detail,
    activity: learned?.activity,
    peak: weekly ? peak : undefined,
    trained: trained < 0 ? model.events.length : trained,
    shares: issue.shares,
    previous,
  }
}
self.onmessage = ({ data }: MessageEvent<Ask>) => {
  try {
    const result = answer(data)
    if (result) self.postMessage(result)
  } catch (error) {
    self.postMessage({
      type: 'error',
      message: String(error),
      id: data.type === 'map' ? data.id : undefined,
      revision: data.type === 'novel' ? data.revision : undefined,
    })
  }
}
