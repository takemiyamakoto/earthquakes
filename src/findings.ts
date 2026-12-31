// The research story as one page. Every number and mark comes from the JSON
// written by research/atlas or scripts/, so a refit updates the page.
import './findings.css'
import { count, type Model } from './catalog.ts'
import { get } from './overlays.ts'
import { ink, intervals, plain, plot, readouts, signed, type Row } from './charts.ts'
import { appear } from './motion.ts'
import type { Study } from './results.ts'
import type { Polar } from './antarctica.ts'
import type { Seam, Sheet } from './patches.ts'

type Gain = { n: number; gain: number; interval: [number, number] }
interface Depths {
  train: number
  test: number
  declustered_test: number
  pinned: { train: number; test: number }
  scores: { model: string; place: number; depth_crps: number; depth_mae: number }[]
  contrasts: { added: string; reference: string; events: string; place: Gain; depth_log: Gain; depth_crps: Gain }[]
}
type Ways = Record<'every event' | 'declustered' | 'one per cell-month' | 'M5.0+' | 'M5.5+' | 'M6.0+', Gain | null>
interface Places {
  cells: number
  cell_km: number
  events: number
  retrospective: Record<string, Ways>
  inspected: Record<string, Ways>
  pooled: Record<string, Ways>
  windows: { start: number; n: number; support: number; curvature: number; crossing: number; both: number }[]
  regions: Record<'support' | 'crossing' | 'both', Gain>
  scrambled: Record<string, { actual: number; null: number[]; p: number }>
}
interface Sequences {
  retrospective: Record<string, Gain>
  inspected: Record<string, Gain>
  windows: { start: number; n: number; expected: number[] }[]
}
interface DepthGroup {
  events: string
  n: number
  scores: { model: string; depth_log: number; depth_crps: number; depth_mae: number }[]
  contrasts: { added: string; reference: string; depth_log: Gain; depth_crps: Gain }[]
}
export type DepthForecast = Record<'retrospective' | 'inspected' | 'rehearsal', DepthGroup[]> & {
  years: { year: number; isolated: Gain; clustered: Gain }[]
}
type Contrast = 'etas over steady' | 'flat over etas' | 'folded over etas' | 'folded over flat' | 'shape, flat' | 'shape, folded' | 'all over etas'
type Horizon = Record<'pooled' | 'retrospective' | 'inspected' | 'rehearsal', Record<Contrast, Gain>> & {
  windows: { start: number; n: number; expected: number; etas: number; gains: number[]; creases: number }[]
}
/** Models are listed as flat, folded, flat with shape, folded with shape. */
export type OutlookStudy = Record<'1' | '7' | '30', Horizon> & { size: Record<'pooled' | 'retrospective' | 'inspected' | 'rehearsal', Record<string, Gain>> }
export interface Replay {
  window: [string, string]
  radius_km: number
  listed: number
  horizons: {
    days: number
    bunch: number
    issues: number
    events: number
    expected: number
    gain_over_etas: number
    large: { expected: number; recorded: number; quiet: number }
    reliability: { n: number; forecast: number; observed: number }[]
    world: { magnitude: number; forecast: number; observed: number }[]
  }[]
}
interface Built {
  fit: { years: [number, number]; events: number; excluded: number }
  patches: Sheet[]
  seams: Seam[]
  longer_record: { recent: { depth_mae: number }; all: { depth_mae: number }; place: Gain; depth_crps: Gain }
  decades: {
    earlier: { sheets: number; seams: number; events: number }
    later: { sheets: number; seams: number; events: number }
    overlapping: number
    within_15_km_and_20_degrees: number
    median_distance_km: number
    median_angle: number
    seams_repeated: { seams: number; within_25_km: number; ordinary_points: number; difference: number; interval: [number, number] }
    seams_repeated_reverse: { seams: number; within_25_km: number; ordinary_points: number; difference: number; interval: [number, number] }
  }
  slab2: {
    sheets: number
    on_slab: number
    median_distance_km: number
    median_angle: number
    within_20_degrees: number
    borrowed_angle: { median: number; smallest: number }
    curvature: { n: number; spearman: number; p: number; median_sheet: number; median_slab: number }
  }
  mechanisms: { depths: string; mechanisms: number; nodal_plane: Angle; stress_axis: Angle }[]
}
type Angle = { sheets: number; mean_angle: number; turned: number; p: number }
interface Synthetic {
  replicates: number
  rows: { scene: 'slab' | 'crossing' | 'volume'; default_depths: boolean; events: number; original_crossing_rate: number; revised_crossing_rate: number; steepest_dip: number | null; crossing_offset_km: number | null; curvature: number | null; true_curvature: number | null }[]
}
interface Observation {
  stations: number
  summary: { cells_with_completeness: number; completeness_above_4_8: number; median_completeness: number; median_depth_error_km: number }
  years: { year: number; n: number; ten: number; thirty_three: number; thirty_five: number; pinned: number }[]
}
interface Diagnosis {
  kamchatka: {
    mainshock: { mag: number; time: string }
    sequence_events: number
    published: { events: number; gain: number }
    top_cell_share: Record<'1' | '5' | '20', number>
    top_cells: { events: number; nats: number; before: number; since_1990: number }[]
    without_sequence: { events: number; gain: number }
    without_group: { events: number; gain: number }
    one_event_per_cell: { events: number; gain: number }
    with_history: { events: number; gain: number }
    with_history_without_sequence: { events: number; gain: number }
    same_sequence_elsewhere: { groups: number; positive: number; gains: { group: number; gain: number }[] }
  }
  crossings: { groups: number; with_crossing: number; mostly_within_8_km_of_10_km: number }
}
export interface Confirmation {
  events: number
  depths: Depths
  protocol: { frozen_at: string; retrieved_at: string; verdicts: { id: string; claim: string; expected: string; passed: boolean; estimates: Gain[] }[] }
}

const percent = (v: number) => Math.round(100 * v) + '%'
const section = (id: string, title: string, body: string) => `<section id="finding-${id}"><h2 class="topic">${title}</h2>${body}</section>`
const row = (label: string, g: Gain, more: Partial<Row> = {}): Row => ({ label, value: g.gain, interval: g.interval, note: count(g.n) + ' events', ...more })
const odds = (p: number) => (p < 0.001 ? 'p < 0.001' : 'p = ' + plain(p, p < 0.095 ? 3 : 2))

export async function findings(host: HTMLElement, model: Model, study: Study) {
  const [depths, places, sequences, built, synthetic, observation, diagnosis, polar, confirmation, forecast, outlook, replay] = await Promise.all([
    get<Depths>('depths.json'),
    get<Places>('places.json'),
    get<Sequences>('sequences.json'),
    get<Built>('structures.json'),
    get<Synthetic>('synthetic.json'),
    get<Observation>('observation.json'),
    get<Diagnosis>('diagnosis.json'),
    get<Polar>('antarctica.json'),
    get<Confirmation>('confirmation.json'),
    get<DepthForecast>('forecast.json'),
    get<OutlookStudy>('outlook.json'),
    get<Replay>('outlook-replay.json'),
  ])
  const text = await import('./story.ts')
  host.innerHTML = text.story({ model, study, depths, places, sequences, built, synthetic, observation, diagnosis, polar, confirmation, forecast, outlook, replay })
  readouts(host)
  appear(host, '.story section > *, .verdicts tbody tr')
  return { stop: () => {} }
}
export type Everything = { model: Model; study: Study; depths: Depths; places: Places; sequences: Sequences; built: Built; synthetic: Synthetic; observation: Observation; diagnosis: Diagnosis; polar: Polar; confirmation: Confirmation; forecast: DepthForecast; outlook: OutlookStudy; replay: Replay }
export { count, ink, intervals, odds, percent, plain, plot, row, section, signed }
