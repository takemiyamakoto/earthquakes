// The 2024–25 replay never reads the live feed. Only the fixed, pre-2024
// probability maps determine the shaded cells, independently of the filters.
import { count, dot, xyz, R, type Quake } from './catalog.ts'
import { Cells } from './outlook.ts'
import { backtestLayer, mixtureOverlay, type BacktestLayer } from './backtest-layer.ts'
import { signals, explain, type Discovery } from './discovery.ts'
import {
  densityTraining,
  densitySummary,
  densityScores,
  densityDetail,
  type DensityModel,
  type DensityScores,
} from './recurrence.ts'
import {
  amorgosReport,
  mixtureTraining,
  mixtureSummary,
  mixtureDetail,
  mixtureScores,
  type MixtureModel,
  type MixtureScores,
  type Amorgos,
} from './mixture.ts'
import {
  frontierTraining,
  frontierScores,
  frontierSummary,
  frontierDetail,
  leaderReport,
  type FrontierModel,
  type FrontierScores,
  type LeaderDiagnosis,
} from './frontier.ts'
import {
  residualTraining,
  residualChanges,
  type ResidualDiagnosis,
  residualSummary,
  residualDetail,
  residualScores,
  combinedReport,
  type ResidualModel,
  type ResidualScores,
  type CombinedDiagnosis,
} from './residual.ts'
import {
  stableTraining,
  stableSummary,
  stableScores,
  stableDetail,
  type StableModel,
  type StableScores,
} from './stable.ts'
import { directionReport, directionDetail, type DirectionDiagnosis } from './direction.ts'
import type { Fit } from './subsurface.ts'
import { get } from './overlays.ts'
import {
  trustData,
  trustTraining,
  trustDetail,
  kamchatkaReport,
  inKamchatka,
  type Kamchatka,
  type TrustScores,
  type TrustModel,
} from './trust.ts'

interface Scores {
  hits: number
  misses: number
  historyHits: number
  geometryOnly: number
  historyOnly: number
  events: number
  gain: number
  empty: number
  historyEmpty: number
}
export interface Test extends Scores {
  area: number
  bands: number
  cells: number
  selected: number
  firstPerMonth: Scores
  withoutTen: Scores
  years: Record<string, Scores>
  bootstrap: { interval: [number, number]; hitRateInterval?: [number, number] }
}
interface FitInfo {
  locations: number
  ancient: number
  km: number
  bands: number
  area: number
}
interface Result {
  layer: BacktestLayer
  probability: Float32Array
  rank: Uint32Array
}
interface Trace {
  steps: number
  trace: {
    step: number
    validation: { events: number; objective: number; gain: number; hits: number; history: number }
  }[]
}
interface DirectModel {
  geometry: Trace
  constantDepth: Trace
  components: number
  eligible: number
  issue: number
  validationThrough: number
}
interface DirectScores {
  againstHistory: Test
  againstConstantDepth: Test
  againstPreviousDepth: Test
  againstPrevious: Test
  againstInitial: Test
}
type Source =
  | 'stable'
  | 'stableFixed'
  | 'stablePlain'
  | 'stableMuted'
  | 'transportMuted'
  | 'residual'
  | 'residualFixed'
  | 'residualPlain'
  | 'muted'
  | 'frontier'
  | 'flatFrontier'
  | 'plain'
  | 'starting'
  | 'incremental'
  | 'mixture'
  | 'matched'
  | 'without'
  | 'density'
  | 'constant'
  | 'activity'
  | 'stats'
  | 'adaptive'
  | 'level'
  | 'direct'
  | 'fixed'
  | 'initial'
  | 'trained'
  | 'original'
  | 'history'
  | 'depth'
const trustQuestions = ['trust', 'control', 'ungated', 'direct-depth', 'old-depth', 'old-search'] as const
const directQuestions = ['direct', 'fixed', 'shape', 'earlier', 'prior-depth'] as const
export type Question =
  | 'transport'
  | 'stable'
  | 'stable-residual'
  | 'stable-frontier'
  | 'stable-plain'
  | 'stable-muted'
  | 'stable-fixed'
  | 'stable-incremental'
  | 'stable-stats'
  | 'stable-history'
  | 'stable-direct'
  | 'residual'
  | 'residual-frontier'
  | 'residual-fixed'
  | 'residual-plain'
  | 'residual-muted'
  | 'residual-incremental'
  | 'residual-stats'
  | 'residual-history'
  | 'frontier'
  | 'frontier-stats'
  | 'frontier-fixed'
  | 'frontier-plain'
  | 'frontier-initial'
  | 'frontier-mix'
  | 'frontier-history'
  | 'leaders'
  | 'mix'
  | 'mix-fixed'
  | 'mix-without'
  | 'mix-geometry'
  | 'mix-activity'
  | 'mix-stats'
  | 'mix-level'
  | 'density'
  | 'density-fixed'
  | 'density-activity'
  | 'density-depth'
  | 'activity'
  | (typeof trustQuestions)[number]
  | (typeof directQuestions)[number]
  | 'history'
  | 'original'
  | 'depth'
  | 'first'
const labels: Record<Source, string> = {
  stable: 'Stable 3D',
  stableFixed: 'Stable 30 km',
  stablePlain: 'No new 3D',
  stableMuted: '3D terms muted',
  transportMuted: 'Direction muted',
  residual: 'Residual 3D',
  residualFixed: 'Residual 30 km',
  residualPlain: 'No new 3D',
  muted: '3D terms muted',
  frontier: 'Frontier',
  flatFrontier: 'Frontier 30 km',
  plain: 'No geometry',
  starting: 'Combined',
  incremental: 'Incremental depth',
  mixture: 'Mixture',
  matched: 'Mixture 30 km',
  without: 'No geometry',
  density: 'Density 3D',
  activity: 'Activity',
  constant: 'Density 30 km',
  stats: 'Depth stats',
  adaptive: 'Adaptive 3D',
  level: 'Adaptive 30 km',
  direct: 'Direct 3D',
  fixed: 'Direct 30 km',
  initial: 'Initial shape',
  trained: 'Trained 3D',
  original: 'First 3D fit',
  history: 'History only',
  depth: 'Earlier 30 km',
}
interface Pair {
  scores: Test
  left: Source
  right: Source
}
interface Attribution {
  historyHits: number
  meanGeometryHits: number
  effects: { name: string; hits: number }[]
}
interface Diagnosis {
  groups: Record<string, { cells: number; occupied: number; events: number }>
  proximity: { geometryMisses: { caughtByOther: { medianKm: number } } }
  concentration: { top: { nats: number }[] }
  nats: number
}
export interface Trial {
  events: Quake[]
  stable: {
    model: StableModel
    scores: StableScores
    changes: ResidualDiagnosis
    direction: DirectionDiagnosis
    effects: Float32Array
  }
  residual: {
    model: ResidualModel
    scores: ResidualScores
    diagnosis: CombinedDiagnosis
    changes: ResidualDiagnosis
    effects: Float32Array
  }
  frontier: {
    model: FrontierModel
    scores: FrontierScores
    diagnosis: LeaderDiagnosis
    occupancy: Float32Array
    intensity: Float32Array
    ranking: Float32Array
    geometryTerms: Float32Array
  }
  mix: {
    weights: Float32Array
    model: MixtureModel
    scores: MixtureScores
    amorgos: Amorgos
    overlay: ReturnType<typeof mixtureOverlay>
  }
  info: FitInfo
  volume: Fit
  directVolume: Fit
  initialVolume: Fit
  effects: Float32Array
  density: DensityModel
  directModel: DirectModel
  trust: ReturnType<typeof trustData>
  discovery: Discovery
  attribution: Attribution
  diagnosis: Diagnosis
  maps: Record<Source, Result>
  pairs: Record<Question, Pair>
  signal: ReturnType<typeof signals>
}
export function comparison(t: Trial, question: Question) {
  const { left, right, scores } = t.pairs[question]
  return { left, right, scores, geometry: t.maps[left], history: t.maps[right] }
}

export function decode(
  cells: Cells,
  buffer: ArrayBuffer,
  selected: number,
  events: Quake[],
  offset = 0,
): Result {
  if (buffer.byteLength !== 8 * cells.n || selected < 1 || selected > cells.n)
    throw new Error('Unexpected forecast grid')
  const view = new DataView(buffer)
  const probability = Float32Array.from({ length: cells.n }, (_, i) =>
    view.getFloat32(4 * (offset + i), true),
  )
  if (!probability.every((p) => p > 0) || Math.abs(probability.reduce((s, p) => s + p, 0) - 1) > 1e-6)
    throw new Error('Invalid probability map')
  const order = Array.from(probability.keys()).sort((a, b) => probability[b] - probability[a] || a - b)
  const rank = new Uint32Array(cells.n),
    mask = new Uint8Array(cells.n)
  order.forEach((c, i) => {
    rank[c] = i + 1
    mask[c] = Number(i < selected)
  })
  return { rank, probability, layer: backtestLayer(cells, mask, events) }
}

async function binary(name: string) {
  const r = await fetch('./data/' + name + '.bin')
  if (!r.ok) throw new Error('Missing ' + name)
  return r.arrayBuffer()
}
export async function loadTrial(catalog: Quake[]): Promise<Trial> {
  const [
    first,
    info,
    bytes,
    discovery,
    volume,
    results,
    forecasts,
    features,
    diagnosis,
    attribution,
    directModel,
    directVolume,
    directResults,
    directMaps,
    trustMaps,
    trustModel,
    trustScores,
    factors,
    kamchatka,
    densityMaps,
    densityModel,
    densityTests,
    effectBytes,
    mixMaps,
    mixTerms,
    mixModel,
    mixScores,
    amorgos,
    stableBytes,
    stableEffects,
    stableModel,
    stableTests,
    stableDiagnosis,
    directions,
    ablations,
    residualBytes,
    residualEffects,
    residualModel,
    residualTests,
    combinedDiagnosis,
    residualDiagnosis,
    frontierBytes,
    frontierDetails,
    frontierEffects,
    frontierModel,
    frontierTests,
    leaders,
  ] = await Promise.all([
    get<Test>('footprint-score.json'),
    get<FitInfo>('footprint-model.json'),
    binary('footprint'),
    get<Discovery>('discovery-model.json'),
    get<Fit>('discovery-volume.json'),
    get<{ againstHistory: Test; againstOriginal: Test; againstConstantDepth: Test }>('discovery-score.json'),
    binary('discovery'),
    binary('discovery-features'),
    get<Diagnosis>('footprint-diagnosis.json'),
    get<Attribution>('footprint-attribution.json'),
    get<DirectModel>('direct-model.json'),
    get<Fit>('direct-volume.json'),
    get<DirectScores>('direct-score.json'),
    binary('direct'),
    binary('trust'),
    get<TrustModel>('trust-model.json'),
    get<TrustScores>('trust-score.json'),
    binary('trust-factors'),
    get<Kamchatka>('kamchatka-diagnosis.json'),
    binary('density'),
    get<DensityModel>('density-model.json'),
    get<DensityScores>('density-score.json'),
    binary('density-effects'),
    binary('mixture'),
    binary('mixture-weights'),
    get<MixtureModel>('mixture-model.json'),
    get<MixtureScores>('mixture-score.json'),
    get<Amorgos>('amorgos.json'),
    binary('stable'),
    binary('stable-effects'),
    get<StableModel>('stable-model.json'),
    get<StableScores>('stable-score.json'),
    get<ResidualDiagnosis>('stable-diagnosis.json'),
    get<DirectionDiagnosis>('direction-diagnosis.json'),
    binary('residual-ablations'),
    binary('residual'),
    binary('residual-effects'),
    get<ResidualModel>('residual-model.json'),
    get<ResidualScores>('residual-score.json'),
    get<CombinedDiagnosis>('combined-diagnosis.json'),
    get<ResidualDiagnosis>('residual-diagnosis.json'),
    binary('frontier'),
    binary('frontier-details'),
    binary('frontier-effects'),
    get<FrontierModel>('frontier-model.json'),
    get<FrontierScores>('frontier-score.json'),
    get<LeaderDiagnosis>('leader-diagnosis.json'),
  ])
  const events = catalog.filter((e) => e.time >= '2024' && e.time < '2026' && e.mag >= 4.8)
  const cells = new Cells(first.bands)
  const original = decode(cells, bytes, first.selected, events)
  const history = decode(cells, bytes, first.selected, events, cells.n)
  const trained = decode(cells, forecasts.slice(0, 8 * cells.n), first.selected, events)
  const depth = decode(cells, forecasts.slice(4 * cells.n), first.selected, events, cells.n)
  const direct = decode(cells, directMaps.slice(0, 8 * cells.n), first.selected, events)
  const fixed = decode(cells, directMaps.slice(0, 8 * cells.n), first.selected, events, cells.n)
  const initial = decode(cells, directMaps.slice(4 * cells.n), first.selected, events, cells.n)
  const adaptive = decode(cells, trustMaps.slice(0, 8 * cells.n), first.selected, events)
  const level = decode(cells, trustMaps.slice(0, 8 * cells.n), first.selected, events, cells.n)
  if (
    densityMaps.byteLength !== 20 * cells.n ||
    densityModel.order.join(',') !== 'trained,fixed,activity,history,depthOnly' ||
    densityModel.issue !== 2024 ||
    densityModel.validationThrough !== 2023 ||
    densityModel.trainingTargetsAtIssue !== 0
  )
    throw new Error('Unexpected density forecast')
  const density = decode(cells, densityMaps.slice(0, 8 * cells.n), first.selected, events)
  const constant = decode(cells, densityMaps.slice(0, 8 * cells.n), first.selected, events, cells.n)
  const activity = decode(cells, densityMaps.slice(8 * cells.n, 16 * cells.n), first.selected, events)
  const stats = decode(cells, densityMaps.slice(12 * cells.n), first.selected, events, cells.n)
  const terms = new DataView(effectBytes)
  if (terms.byteLength !== cells.n * 20) throw new Error('Missing 3D contributions')
  const effects = Float32Array.from({ length: cells.n * 5 }, (_, i) => terms.getFloat32(i * 4, true))
  for (let i = 0; i < cells.n; i++) {
    let sum = 0
    for (let j = 0; j < 5; j++) sum += effects[5 * i + j]
    if (!(Math.abs(sum - Math.log(density.probability[i] / constant.probability[i])) < 1e-5))
      throw new Error('3D contributions disagree with the forecast')
  }
  if (
    mixMaps.byteLength !== 20 * cells.n ||
    mixTerms.byteLength !== 12 * cells.n ||
    mixModel.issue !== 2024 ||
    mixModel.through !== 2025 ||
    mixModel.validationThrough !== 2023 ||
    mixModel.trainingTargetsAtIssue !== 0 ||
    mixModel.order.join(',') !== 'mixture,fixed,noGeometry,uniform,global' ||
    amorgos.cell !== mixScores.amorgosCell ||
    amorgos.maps.trained.rank !== density.rank[amorgos.cell]
  )
    throw new Error('Unexpected mixture forecast')
  const mixture = decode(cells, mixMaps.slice(0, 8 * cells.n), first.selected, events)
  const matched = decode(cells, mixMaps.slice(0, 8 * cells.n), first.selected, events, cells.n)
  const without = decode(cells, mixMaps.slice(8 * cells.n, 16 * cells.n), first.selected, events)
  const view = new DataView(mixTerms)
  const weights = Float32Array.from({ length: cells.n * 3 }, (_, i) => view.getFloat32(i * 4, true))
  const support = new Uint8Array(cells.n)
  const combined = new Float64Array(cells.n)
  const experts = [density, activity, stats]
  let total = 0
  for (let i = 0; i < cells.n; i++) {
    let sum = 0
    support[i] = mixture.layer.selected[i]
    for (const [j, map] of experts.entries()) {
      const w = weights[i * 3 + j]
      if (!(w >= 0 && w <= 1)) throw new Error('Invalid mixture weight')
      support[i] |= map.layer.selected[i]
      sum += w
      combined[i] += w * map.probability[i]
    }
    if (Math.abs(sum - 1) > 1e-6) throw new Error('Mixture weights do not sum to one')
    total += combined[i]
  }
  if (combined.some((p, i) => Math.abs(p / total / mixture.probability[i] - 1) > 1e-6))
    throw new Error('Weights do not reproduce frozen mixture')
  const mix = {
    model: mixModel,
    scores: mixScores,
    amorgos,
    weights,
    overlay: mixtureOverlay(cells, weights, support),
  }
  if (
    frontierBytes.byteLength !== 16 * cells.n ||
    frontierDetails.byteLength !== 16 * cells.n ||
    frontierEffects.byteLength !== 12 * cells.n ||
    frontierModel.order.join(',') !== 'frontier,fixed,noGeometry,initial' ||
    frontierModel.issue !== 2024 ||
    frontierModel.through !== 2025 ||
    frontierModel.validationThrough !== 2023 ||
    frontierModel.trainingTargetsAtIssue !== 0 ||
    leaders.selected !== first.selected ||
    leaders.cells !== cells.n
  )
    throw new Error('Unexpected Frontier inputs')
  const readPair = (bytes: ArrayBuffer, j: number) =>
    decode(
      cells,
      bytes.slice(8 * cells.n * Math.floor(j / 2), 8 * cells.n * (1 + Math.floor(j / 2))),
      first.selected,
      events,
      (j % 2) * cells.n,
    )
  function loadCorrections(name: string, bytes: ArrayBuffer, terms: ArrayBuffer, model: ResidualModel) {
    if (
      bytes.byteLength !== 16 * cells.n ||
      terms.byteLength !== 16 * cells.n ||
      model.order.join(',') !== name + ',fixed,noGeometry,muted' ||
      model.effects.join(',') !== 'logIntensity,logRank,geometryIntensity,geometryRank' ||
      model.issue !== 2024 ||
      model.through !== 2025 ||
      model.bands !== first.bands ||
      model.area !== first.area ||
      model.minimum !== 4.8 ||
      model.validationThrough !== 2023 ||
      model.trainingTargetsAtIssue !== 0
    )
      throw new Error('Unexpected ' + name + ' inputs')
    const view = new DataView(terms)
    const corrections = Float32Array.from({ length: 4 * cells.n }, (_, i) => view.getFloat32(i * 4, true))
    if (!corrections.every(Number.isFinite)) throw new Error('Invalid ' + name + ' corrections')
    return corrections
  }
  const corrections = loadCorrections('residual', residualBytes, residualEffects, residualModel)
  const stableTerms = loadCorrections('stable', stableBytes, stableEffects, stableModel)
  if (
    combinedDiagnosis.selected !== first.selected ||
    residualDiagnosis.mapsSha256 !== residualTests.mapsSha256 ||
    residualDiagnosis.samples.all.events !== events.length ||
    combinedDiagnosis.cells !== cells.n ||
    ablations.byteLength !== 8 * cells.n ||
    directions.cells !== cells.n ||
    directions.selected !== first.selected ||
    directions.events !== events.length ||
    directions.sources.maps !== residualTests.mapsSha256 ||
    stableDiagnosis.mapsSha256 !== stableTests.mapsSha256 ||
    stableDiagnosis.samples.all.events !== events.length ||
    stableTests.groups.baselines.count !== 49
  )
    throw new Error('Mismatched replay diagnosis')
  const frontier = readPair(frontierBytes, 0)
  const incremental = readPair(frontierDetails, 0)
  const ranking = readPair(frontierDetails, 3)
  const starting = readPair(frontierBytes, 3)
  if (
    frontier.layer.selected.some(
      (s, i) =>
        s !== ranking.layer.selected[i] || starting.layer.selected[i] !== incremental.layer.selected[i],
    )
  )
    throw new Error('Probability map does not preserve its selected cells')
  const effectView = new DataView(frontierEffects)
  const geometryTerms = Float32Array.from({ length: 3 * cells.n }, (_, i) =>
    effectView.getFloat32(i * 4, true),
  )
  if (!geometryTerms.every(Number.isFinite)) throw new Error('Invalid Frontier geometry contributions')
  const study = {
    model: frontierModel,
    geometryTerms,
    scores: frontierTests,
    diagnosis: leaders,
    occupancy: readPair(frontierDetails, 1).probability,
    intensity: readPair(frontierDetails, 2).probability,
    ranking: ranking.probability,
  }
  const maps = {
    stable: readPair(stableBytes, 0),
    stableFixed: readPair(stableBytes, 1),
    stablePlain: readPair(stableBytes, 2),
    stableMuted: readPair(stableBytes, 3),
    transportMuted: readPair(ablations, 0),
    residual: readPair(residualBytes, 0),
    residualFixed: readPair(residualBytes, 1),
    residualPlain: readPair(residualBytes, 2),
    muted: readPair(residualBytes, 3),
    frontier,
    flatFrontier: readPair(frontierBytes, 1),
    plain: readPair(frontierBytes, 2),
    starting,
    incremental,
    mixture,
    matched,
    without,
    density,
    constant,
    activity,
    stats,
    trained,
    original,
    history,
    depth,
    direct,
    fixed,
    initial,
    adaptive,
    level,
  }
  const trust = trustData(
    cells,
    trustMaps,
    factors,
    trustModel,
    trustScores,
    kamchatka,
    [history, direct, adaptive].map((r) => r.layer.selected),
  )
  // For the shape ablation, the original component frame stays in place
  // and the learned masses are identical on both sides.
  const initialVolume: Fit = {
    fit: volume.fit,
    patches: volume.patches.map((p, i) => {
      const q = directVolume.patches[i]
      if (!q || q.n !== p.n || p.origin.some((v, j) => Math.abs(v - q.origin[j]) > 1e-7))
        throw new Error('Mismatched starting geometry')
      return { ...p, weight: q.weight }
    }),
  }
  const pairs: Trial['pairs'] = {
    transport: { scores: directions.transportScore, left: 'residual', right: 'transportMuted' },
    stable: { scores: stableTests.comparisons.starting, left: 'stable', right: 'starting' },
    'stable-residual': { scores: stableTests.comparisons.residual, left: 'stable', right: 'residual' },
    'stable-frontier': { scores: stableTests.comparisons.frontier, left: 'stable', right: 'frontier' },
    'stable-plain': { scores: stableTests.comparisons.noGeometry, left: 'stable', right: 'stablePlain' },
    'stable-muted': { scores: stableTests.comparisons.muted, left: 'stable', right: 'stableMuted' },
    'stable-fixed': { scores: stableTests.comparisons.fixed, left: 'stable', right: 'stableFixed' },
    'stable-incremental': {
      scores: stableTests.comparisons.incremental,
      left: 'stable',
      right: 'incremental',
    },
    'stable-stats': { scores: stableTests.comparisons.depthOnly, left: 'stable', right: 'stats' },
    'stable-history': { scores: stableTests.comparisons.history, left: 'stable', right: 'history' },
    'stable-direct': {
      scores: stableTests.comparisons.transportMuted,
      left: 'stable',
      right: 'transportMuted',
    },
    residual: { scores: residualTests.comparisons.starting, left: 'residual', right: 'starting' },
    'residual-frontier': { scores: residualTests.comparisons.frontier, left: 'residual', right: 'frontier' },
    'residual-fixed': { scores: residualTests.comparisons.fixed, left: 'residual', right: 'residualFixed' },
    'residual-plain': {
      scores: residualTests.comparisons.noGeometry,
      left: 'residual',
      right: 'residualPlain',
    },
    'residual-muted': { scores: residualTests.comparisons.muted, left: 'residual', right: 'muted' },
    'residual-incremental': {
      scores: residualTests.comparisons.incremental,
      left: 'residual',
      right: 'incremental',
    },
    'residual-stats': { scores: residualTests.comparisons.depthOnly, left: 'residual', right: 'stats' },
    'residual-history': { scores: residualTests.comparisons.history, left: 'residual', right: 'history' },
    frontier: { scores: frontierTests.comparisons.incremental, left: 'frontier', right: 'incremental' },
    'frontier-stats': { scores: frontierTests.comparisons.depthOnly, left: 'frontier', right: 'stats' },
    'frontier-history': { scores: frontierTests.comparisons.history, left: 'frontier', right: 'history' },
    'frontier-plain': { scores: frontierTests.comparisons.noGeometry, left: 'frontier', right: 'plain' },
    'frontier-fixed': { scores: frontierTests.comparisons.fixed, left: 'frontier', right: 'flatFrontier' },
    'frontier-initial': { scores: frontierTests.comparisons.initial, left: 'frontier', right: 'starting' },
    'frontier-mix': { scores: frontierTests.comparisons.mixture, left: 'frontier', right: 'mixture' },
    leaders: { scores: leaders.score, left: 'stats', right: 'incremental' },
    mix: { scores: mixScores.comparisons.history, left: 'mixture', right: 'history' },
    'mix-fixed': { scores: mixScores.comparisons.fixed, left: 'mixture', right: 'matched' },
    'mix-without': { scores: mixScores.comparisons.noGeometry, left: 'mixture', right: 'without' },
    'mix-geometry': { scores: mixScores.comparisons.density, left: 'mixture', right: 'density' },
    'mix-activity': { scores: mixScores.comparisons.activity, left: 'mixture', right: 'activity' },
    'mix-stats': { scores: mixScores.comparisons.depthOnly, left: 'mixture', right: 'stats' },
    'mix-level': { scores: mixScores.comparisons.densityFixed, left: 'mixture', right: 'constant' },
    density: { scores: densityTests.againstHistory, left: 'density', right: 'history' },
    'density-fixed': { scores: densityTests.againstConstantDepth, left: 'density', right: 'constant' },
    'density-activity': { scores: densityTests.againstActivity, left: 'density', right: 'activity' },
    'density-depth': { scores: densityTests.againstDepthOnly, left: 'density', right: 'stats' },
    activity: { scores: densityTests.activityAgainstHistory, left: 'activity', right: 'history' },
    trust: { scores: trustScores.againstHistory, left: 'adaptive', right: 'history' },
    control: { scores: trustScores.againstConstantDepth, left: 'adaptive', right: 'level' },
    ungated: { scores: trustScores.againstDirect, left: 'adaptive', right: 'direct' },
    'direct-depth': { scores: trustScores.againstDirectDepth, left: 'adaptive', right: 'fixed' },
    'old-depth': { scores: trustScores.againstPreviousDepth, left: 'adaptive', right: 'depth' },
    'old-search': { scores: trustScores.againstPrevious, left: 'adaptive', right: 'trained' },
    direct: { scores: directResults.againstHistory, left: 'direct', right: 'history' },
    fixed: { scores: directResults.againstConstantDepth, left: 'direct', right: 'fixed' },
    'prior-depth': { scores: directResults.againstPreviousDepth, left: 'direct', right: 'depth' },
    earlier: { scores: directResults.againstPrevious, left: 'direct', right: 'trained' },
    shape: { scores: directResults.againstInitial, left: 'direct', right: 'initial' },
    history: { scores: results.againstHistory, left: 'trained', right: 'history' },
    original: { scores: results.againstOriginal, left: 'trained', right: 'original' },
    depth: { scores: results.againstConstantDepth, left: 'trained', right: 'depth' },
    first: { scores: first, left: 'original', right: 'history' },
  }
  const hits = (r: Result) => events.filter((e) => r.layer.outcomes.get(e)).length
  const last = discovery.windows.at(-1)!
  if (
    events.filter(inKamchatka).length !== kamchatka.all.events ||
    directModel.issue !== 2024 ||
    directModel.validationThrough !== 2023 ||
    directModel.components !== directVolume.patches.length ||
    directModel.components !== volume.patches.length ||
    directModel.eligible !== directVolume.fit.events ||
    last.trainingTargets ||
    last.issue !== 2024 ||
    volume.patches.length !== last.components ||
    volume.fit.events !== last.depths ||
    info.bands !== first.bands ||
    info.area !== first.area ||
    !Object.values(pairs).every(
      ({ scores: s, left, right }) =>
        s.events === events.length &&
        s.cells === cells.n &&
        Math.ceil(info.area * cells.n) === s.selected &&
        hits(maps[left]) === s.hits &&
        hits(maps[right]) === s.historyHits,
    )
  )
    throw new Error('Forecast and catalog do not agree')
  return {
    events,
    info,
    volume,
    directVolume,
    initialVolume,
    directModel,
    discovery,
    diagnosis,
    attribution,
    effects,
    mix,
    stable: {
      model: stableModel,
      scores: stableTests,
      changes: stableDiagnosis,
      direction: directions,
      effects: stableTerms,
    },
    residual: {
      model: residualModel,
      scores: residualTests,
      diagnosis: combinedDiagnosis,
      changes: residualDiagnosis,
      effects: corrections,
    },
    frontier: study,
    density: densityModel,
    maps,
    pairs,
    trust,
    signal: signals(discovery, features, history.probability, trained.probability),
  }
}

const $ = (id: string) => document.getElementById(id)!
const rate = (n: number, d: number, digits = 1) => ((100 * n) / d).toFixed(digits) + '%'
const signed = (v: number, digits = 0) => (v > 0 ? '+' : '') + v.toFixed(digits)

function directTraining(t: Trial, control: boolean) {
  const model = t.directModel
  const { steps, trace } = control ? model.constantDepth : model.geometry
  const gain = trace.map((row) => row.validation.objective - trace[0].validation.objective)
  const lo = Math.min(...gain),
    hi = Math.max(...gain)
  const x = (i: number) => 6 + (228 * i) / (trace.length - 1)
  const y = (v: number) => 54 - (47 * (v - lo)) / (hi - lo || 1)
  const path = gain.map((v, i) => x(i) + ',' + y(v)).join(' ')
  const median = (values: number[]) => {
    values.sort((a, b) => a - b)
    const k = values.length >> 1
    return (values[k] + values[(values.length - 1) >> 1]) / 2
  }
  const dimensions = (fit: Fit) => [
    median(fit.patches.map((p) => p.spread[0])),
    median(fit.patches.map((p) => p.spread[1])),
    median(fit.patches.map((p) => p.sigma)),
  ]
  const before = dimensions(t.initialVolume)
  const after = dimensions(t.directVolume)
  $('test-training').innerHTML = `
    <p>Every two years, Makoto compared a map built from earlier data with the next epicenters. Errors across the whole map changed the length, width, thickness, tilt, bend, offset and weight of each curved component.</p>
    <p>Training ran on 2000–15. We used ${count(trace[0].validation.events)} events in 2016–23 to choose when to stop, then refitted through 2023.</p>
    <div class="test-curve">
      <b>${control ? '30 km control' : 'Direct 3D'} · validation gain</b>
      <svg viewBox="0 0 240 62" role="img" aria-label="Change in validation objective. Peak at update ${steps} of ${trace.length - 1}">
        <path d="M6 ${y(0)}H234" stroke="currentColor" opacity=".35"/>
        <polyline points="${path}" stroke="var(--ice)" stroke-width="1.6" fill="none"/>
        <circle cx="${x(steps)}" cy="${y(gain[steps])}" r="3.5" fill="#ffac82"/>
        <circle id="test-cursor" r="5.5" fill="none" stroke="white"/>
      </svg>
      <input type="range" id="test-step" min="0" max="${trace.length - 1}" value="${steps}" aria-label="Inspect validation update"/>
      <div><span>0</span><span>Best · ${steps}</span><span>${trace.length - 1}</span></div>
      <output for="test-step" id="test-step-value"></output>
    </div>
    <p>Training rewards log probability and a gradual version of the 5% hit cutoff. The orange dot marks the best combined score. The slider shows validation scores only.</p>
    <p>${count(model.components)} components · ${count(model.eligible)} eligible M4+ depths. Median scales in km for Direct 3D</p>
    <table><thead><tr><th>Scale</th><th>Initial</th><th>Learned</th></tr></thead><tbody>
    ${['Length', 'Width', 'Thickness'].map((label, i) => `<tr><td>${label}</td><td>${before[i].toFixed(1)}</td><td>${after[i].toFixed(1)}</td></tr>`).join('')}
    </tbody></table>
    <p><a href="#backtest?compare=shape&cut=tonga">Compare shapes below Tonga →</a></p>
    <p>Blue shows the fitted density. The map integrates each component over 0–700 km and rescales its mass before adjusting history. Locations alone cannot identify a physical cause.</p>`
  const slider = $('test-step') as HTMLInputElement
  function show() {
    const i = +slider.value
    const score = trace[i].validation
    $('test-cursor').setAttribute('cx', String(x(i)))
    $('test-cursor').setAttribute('cy', String(y(gain[i])))
    $('test-step-value').innerHTML =
      `Update ${i} · ${signed(gain[i], 5)} vs start<br>${count(score.hits)} hits · ${signed(score.gain, 4)} nats/event vs history`
  }
  slider.oninput = show
  show()
}

function scoreboard(t: Trial, adaptive = false) {
  const list = adaptive ? trustQuestions : directQuestions
  return `<p>Positive values favor ${adaptive ? 'Adaptive 3D' : 'Direct 3D'} over the named map. The last column gives log score per event.</p>
    <table><thead><tr><th>Other map</th><th>Hits</th><th>Nats</th></tr></thead><tbody>
    ${list
      .map((q) => {
        const { scores: s, right } = t.pairs[q]
        return `<tr><td><a href="#backtest?compare=${q}">${labels[right]}</a></td><td>${signed(s.hits - s.historyHits)}</td><td>${Math.abs(s.gain) < 0.00005 ? '≈ 0' : signed(s.gain, 4)}</td></tr>`
      })
      .join('')}
    </tbody></table>`
}

function directSummary(q: Question) {
  const note =
    q === 'fixed'
      ? 'The control trained on the same events at 30 km depth. Both differences are uncertain.'
      : q === 'shape'
        ? 'With weights fixed, reshaping gained 86 hits in 2016–23 validation and lost 4 in the replay.'
        : q === 'prior-depth'
          ? 'The earlier control used 30 km depths and the original search settings.'
          : q === 'earlier'
            ? 'The earlier fit chose among 24 settings. Direct 3D learned from errors on the map.'
            : 'History had more hits. The log score gain is uncertain.'
  return `<p class="test-summary">${note} ${q === 'direct' ? '<a href="#backtest?compare=fixed">Test depth →</a>' : ''}</p>`
}

function shapeChange(t: Trial, e: Quake, cell: number) {
  const ratio = t.maps.direct.probability[cell] / t.maps.initial.probability[cell]
  let closest = -Infinity,
    index = 0
  t.directVolume.patches.forEach(({ origin: [lat, lon] }, i) => {
    const c = dot(e.point, xyz(lat, lon))
    if (c > closest) {
      closest = c
      index = i
    }
  })
  const a = t.initialVolume.patches[index],
    b = t.directVolume.patches[index]
  const km = R * Math.acos(Math.min(1, closest))
  const shift = (v: number, w: number) => v.toFixed(1) + ' → ' + w.toFixed(1) + ' km'
  return `<details><summary>What changed in 3D?</summary>
    <p>At the same component weights, changing shape alone moved the cell from #${count(t.maps.initial.rank[cell])} to #${count(t.maps.direct.rank[cell])}. Probability changed by ${signed((ratio - 1) * 100, 2)}%.</p>
    <p>The nearest component center lies ${Math.round(km)} km away horizontally. Its fitted scales changed during training.</p>
    <div class="test-shifts"><span>Length</span><b>${shift(a.spread[0], b.spread[0])}</b><span>Width</span><b>${shift(a.spread[1], b.spread[1])}</b><span>Thickness</span><b>${shift(a.sigma, b.sigma)}</b></div>
    <p>This example uses only latitude and longitude. The cell probability combines all components and history.</p></details>`
}

// The search grid contains validation outcomes only. Exploring it cannot
// change either fitted map, the 5% area or the 2024–25 score.
export function searchReport(t: Trial, question: Question, other: boolean) {
  const adaptive = t.pairs[question].left === 'adaptive'
  $('test-kam').hidden = !adaptive
  const mixture = t.pairs[question].left === 'mixture'
  $('test-amorgos').hidden = !mixture
  const frontier = t.pairs[question].left === 'frontier' || question === 'leaders'
  $('test-leaders').hidden = !frontier
  const residual = t.pairs[question].left === 'residual'
  $('test-combined').hidden = !residual
  const swaps = question === 'stable' || question === 'residual'
  $('test-swaps').hidden = !swaps
  if (swaps) $('swaps-content').innerHTML = residualChanges(t, question)
  const stable = t.pairs[question].left === 'stable'
  $('test-direction').hidden = !(stable || residual)
  if (stable || residual) $('direction-content').innerHTML = directionReport(t.stable.direction)
  if (stable) {
    $('test-search').querySelector('summary')!.textContent = 'How Makoto weighs the geometry'
    $('test-training').innerHTML = stableTraining(t)
    return
  }
  if (residual) {
    $('combined-content').innerHTML = combinedReport(t)
    $('test-search').querySelector('summary')!.textContent = 'How Makoto learns from earlier errors'
    $('test-training').innerHTML = residualTraining(t)
    return
  }
  if (frontier) {
    $('leaders-content').innerHTML = leaderReport(t)
    $('test-search').querySelector('summary')!.textContent = 'How Makoto learns activity and repeats'
    $('test-training').innerHTML = frontierTraining(t)
    return
  }
  if (mixture) {
    $('test-search').querySelector('summary')!.textContent = 'How Makoto learns the weights'
    $('test-training').innerHTML = mixtureTraining(t)
    $('amorgos-content').innerHTML = amorgosReport(t)
    return
  }
  if (t.pairs[question].left === 'density' || question === 'activity') {
    $('test-search').querySelector('summary')!.textContent = 'How Makoto learned from past errors'
    $('test-training').innerHTML = densityTraining(t)
    return
  }
  if (adaptive) {
    $('test-search').querySelector('summary')!.textContent = 'How Makoto learns the weight'
    $('test-training').innerHTML = trustTraining(t)
    return
  }
  const direct = t.pairs[question].left === 'direct'
  $('test-search').querySelector('summary')!.textContent = direct
    ? 'How errors reshape the volume'
    : 'How Makoto chose the geometry'
  if (direct) return directTraining(t, question === 'fixed' && other)
  const { selected, candidates } = t.discovery
  const best = candidates[selected]
  const view = $('test-training')
  const pieces = candidates
    .map(({ design, strength, hits, history }, i) => {
      const k = hits - history
      const label =
        design.capacity + ' events, ' + design.along + '× length, ' + strength * 100 + '% strength'
      return (
        (i % 4 === 0 ? '<span>' + design.capacity + ' · ' + design.along + '×</span>' : '') +
        `<button aria-label="${label}, ${signed(k)} hits versus history" class="${k >= 0 ? 'hit' : 'miss'} ${i === selected ? 'best' : ''}"><b>${signed(k)}</b></button>`
      )
    })
    .join('')
  view.innerHTML = `<p>Makoto learned curves and how to use them on 1996–2015 forecasts. We tested six 3D fits at four strengths. The most hits in 2016–23 won.</p>
    <p>Extra hits vs history · ${count(best.events)} events</p>
    <div id="test-grid"><span>Size · span</span><span>25%</span><span>50%</span><span>75%</span><span>100%</span>${pieces}</div>
    <p id="test-candidate" aria-live="polite"></p>
    <p>Size limits events per group. Span scales the longest axis. Columns set the strength of the forecast adjustment. The outline marks the selected fit.</p>
    <p>The refit through 2023 used ${count(t.volume.fit.events)} M4+ locations with nondefault depths. The trained volume combines ${count(t.volume.patches.length)} 3D components. Its projection, local contrast, deep fraction, dip and curvature adjust the history map.</p>
    <p>The shapes describe reported earthquakes. They can’t identify a cause or predict an event time.</p>`
  const choices = view.querySelectorAll<HTMLButtonElement>('#test-grid button')
  function show(i: number) {
    const c = candidates[i]
    choices.forEach((b, j) => b.setAttribute('aria-pressed', String(i === j)))
    $('test-candidate').textContent =
      (i === selected ? 'Selected fit' : 'Alternative') +
      ' · ' +
      count(c.hits) +
      ' hits. Changes by two-year period from 2016 to 2023 were ' +
      c.windows.map((w) => signed(w.hits - w.history)).join(', ') +
      '.'
  }
  choices.forEach((b, i) => (b.onclick = () => show(i)))
  show(selected)
}

// Keep the same worldwide rankings and probabilities when restricting
// the scorecard to the three retrospective Kamchatka blocks.
export function localScores(t: Trial, question: Question) {
  const { geometry: g, history: h } = comparison(t, question)
  let hits = 0,
    historyHits = 0,
    geometryOnly = 0,
    historyOnly = 0,
    nats = 0
  const list = t.events.filter(inKamchatka)
  for (const e of list) {
    const i = g.layer.cells.index(e.lat, e.lon)
    const a = g.layer.selected[i],
      b = h.layer.selected[i]
    hits += a
    historyHits += b
    geometryOnly += Number(a > b)
    historyOnly += Number(a < b)
    nats += Math.log(g.probability[i] / h.probability[i])
  }
  return { hits, historyHits, geometryOnly, historyOnly, gain: nats / list.length, events: list.length }
}

export function report(t: Trial, question: Question, other: boolean, local = false) {
  const { scores: s, left, right } = comparison(t, question)
  const a = labels[left],
    b = labels[right]
  const row = local ? localScores(t, question) : s
  const hits = other ? row.historyHits : row.hits
  const precision = left === 'stable' || left === 'residual' || left === 'frontier' ? 2 : 1
  $('test-percent').textContent = rate(hits, row.events)
  $('test-caption').textContent =
    (other ? b : a) + ' · ' + rate(hits, row.events) + (local ? ' Kamchatka' : ' globally')
  $('test-global').textContent = count(hits) + ' of ' + count(row.events) + ' inside'
  $('test-outside').textContent = count(row.events - hits) + ' outside'
  $('test-meter').style.setProperty('--share', rate(hits, row.events))
  $('test-scope').textContent = local
    ? 'Kamchatka · Jul–Sep 2025. M4.8+ hits in the global top 5%. Region chosen after scoring.'
    : 'Global M4.8+ hits in the top 5% of Earth. Exploratory replay, fit through 2023.'
  $('test-method').querySelector('summary')!.textContent = local
    ? 'Global scores & uncertainty'
    : 'Scores & uncertainty'
  $('test-empty').textContent =
    count(other ? s.historyEmpty : s.empty) + ' of ' + count(s.selected) + ' shaded cells had no M4.8+ event.'
  const { groups, proximity, concentration, nats } = t.diagnosis
  const g = groups.geometryOnly,
    h = groups.historyOnly
  const audit = t.attribution
  const isDirect = left === 'direct'
  const adaptive = left === 'adaptive'
  if (adaptive) $('test-kam-content').innerHTML = kamchatkaReport(t, local)
  const density = left === 'density' || question === 'activity'
  const mixture = left === 'mixture'
  const frontier = left === 'frontier' || question === 'leaders'
  const residual = left === 'residual'
  const stable = left === 'stable'
  const prefix = stable
    ? 'stable'
    : residual
      ? 'residual'
      : frontier
        ? 'frontier'
        : mixture
          ? 'mixture'
          : density
            ? 'density'
            : adaptive
              ? 'trust'
              : isDirect
                ? 'direct'
                : 'discovery'
  const summary =
    question === 'trust'
      ? 'The log score improved. History caught 12 more events. <a href="#backtest?compare=control">Compare 30 km →</a>'
      : question === 'control'
        ? 'Fixed depth caught nine more events. The log score gain for 3D is uncertain.'
        : question === 'ungated'
          ? 'Adaptive 3D varies how much of the Direct 3D adjustment to use in each cell.'
          : question === 'old-depth'
            ? 'The earlier fixed-depth fit had 11 fewer hits. Log scores were within a millionth of a nat per event.'
            : question === 'old-search'
              ? 'The earlier search chose from 24 configurations using 2016–23.'
              : 'Direct 30 km uses the earlier constant-depth fit at full strength.'
  const why = stable
    ? stableSummary(t, question)
    : question === 'transport'
      ? '<p class="test-summary">This retrospective check turns off directional terms in Residual 3D. The earlier Direct 3D features stay on. <a href="#backtest?compare=residual">Compare with Combined →</a></p>'
      : residual
        ? residualSummary(t, question)
        : question === 'leaders'
          ? '<p class="test-summary">Depth stats put more probability in cells both maps missed. <a href="#backtest?compare=frontier">Return to Frontier →</a></p>'
          : frontier
            ? frontierSummary(t, question)
            : mixture
              ? mixtureSummary(t, question)
              : density
                ? densitySummary(t, question)
                : adaptive
                  ? `<p class="test-summary">${summary}</p>`
                  : isDirect
                    ? directSummary(question)
                    : question === 'first'
                      ? `<p>At the 5% cutoff, only ${g.occupied} of ${g.cells} added cells held events, versus ${h.occupied} removed cells. The share deeper than 70 km accounted for about ${Math.round(-audit.effects[1].hits)} lost hits in a later analysis. <a href="#backtest/us6000qvbw?compare=first">See a near miss →</a></p>`
                      : question === 'depth'
                        ? '<p>The control refits the same locations at 30 km. Measured depths gave a few extra hits, but no clear overall advantage.</p>'
                        : question === 'original'
                          ? '<p class="test-summary">The new fit learned from more depths and used earlier forecast accuracy to select the geometry. <a href="#backtest/us6000pxvx?compare=original">See a recovered hit →</a></p>'
                          : '<p class="test-summary">History had more hits. Trained 3D had a better log score. <a href="#backtest?compare=depth">Is depth the reason?</a></p>'
  $('test-comparison').innerHTML =
    `<span>${a} ${rate(row.hits, row.events, precision)}</span> vs ${b} ${rate(row.historyHits, row.events, precision)}.<br>${count(row.geometryOnly)} gained · ${count(row.historyOnly)} lost · <b>${signed(row.hits - row.historyHits)} net hit${Math.abs(row.hits - row.historyHits) === 1 ? '' : 's'}</b>${isDirect || adaptive || density || mixture || frontier || residual || stable || local ? `<br>Log score · ${signed(row.gain, question === 'old-depth' ? 7 : residual || stable ? 6 : 4)} nats/event` : ''}`
  $('test-context').innerHTML = local
    ? frontier || residual || stable
      ? `<p class="test-summary">The cutoff is global. <a href="#backtest?compare=${question}">All events →</a></p>`
      : mixture
        ? '<p class="test-summary">Kamchatka uses the same global cutoff. <a href="#backtest?compare=mix">Return to all events →</a></p>'
        : density
          ? '<p class="test-summary">The 3D map caught four more events than fixed depth in this region, with a lower log score. <a href="#backtest?compare=density-fixed">Global comparison →</a></p>'
          : question === 'ungated'
            ? '<p class="test-summary">One cell fell below the cutoff, losing 13 hits. Another gained one. <a href="#backtest/us6000qwd8?compare=ungated&case=kamchatka">Inspect the 13 misses →</a></p>'
            : '<p class="test-summary">All 707 events across three regions. Filters change the dots only. <a href="#backtest?compare=ungated&case=kamchatka">Compare with Direct 3D →</a></p>'
    : why
  const [low, high] = s.bootstrap.interval
  const conf = s.bootstrap.hitRateInterval
  const caveat = conf && conf[0] <= 0 && conf[1] >= 0 ? 'The hit rate difference is uncertain.' : ''
  $('test-analysis').innerHTML = `
    <table><thead><tr><th>Period</th><th>${a}</th><th>${b}</th></tr></thead><tbody>
    ${Object.entries({ ...s.years, 'Both years': s })
      .map(
        ([key, v]) =>
          `<tr><td>${key}</td><td>${rate(v.hits, v.events, precision)}</td><td>${rate(v.historyHits, v.events, precision)}</td></tr>`,
      )
      .join('')}</tbody></table>
    ${conf ? `<p>95% block interval for the hit rate difference, ${signed(conf[0] * 100, 2)} to ${signed(conf[1] * 100, 2)} percentage points. ${caveat}</p>` : ''}
    <p>${a} vs ${b} across all cells. The log score changed by ${signed(s.gain, question === 'old-depth' ? 7 : residual || stable ? 6 : 4)} nats per event. The 95% block interval runs from ${signed(low, 4)} to ${signed(high, 4)}.</p>
    <p>We resampled 5° × 5° regions by quarter 2,000 times. Higher log scores mean more probability at observed epicenters.</p>
    <p>One event per cell per month gives ${signed(s.firstPerMonth.hits - s.firstPerMonth.historyHits)} hits and ${signed(s.firstPerMonth.gain, 4)} nats/event. Omitting exact 10 km depths gives ${signed(s.withoutTen.hits - s.withoutTen.historyHits)} hits and ${signed(s.withoutTen.gain, 4)} nats/event.</p>
    ${stable ? stableScores(t) : residual ? residualScores(t) : frontier ? frontierScores(t) : mixture ? mixtureScores(t) : density ? densityScores(t) : adaptive ? scoreboard(t, true) : ''}
    ${
      isDirect
        ? scoreboard(t) +
          `<p>Reshaping alone gained ${t.pairs.shape.scores.geometryOnly} hits and lost ${t.pairs.shape.scores.historyOnly}. Three areas near Kamchatka in July–September 2025 accounted for 72% of the net log-score loss. None of their 707 events changed hit status. We identified these clusters after scoring.</p>
    <p><a href="#backtest/us6000mkfz?compare=shape">Gain · Indonesia →</a> &nbsp; <a href="#backtest/us6000rl31?compare=shape">Loss · Afghanistan →</a></p>`
        : ''
    }
    ${
      question === 'first'
        ? `<p>The first fit optimized probability across all cells. Events lost at the cutoff were a median ${proximity.geometryMisses.caughtByOther.medianKm.toFixed(1)} km outside.</p>
    <p>Holding all geometry inputs at their training means left ${count(audit.meanGeometryHits)} hits, ${audit.historyHits - audit.meanGeometryHits} below history. The table averages the change in hits across all 24 orders of restoring those inputs. This checks the model after scoring. Inputs can be correlated.</p>
    <table><tbody>${audit.effects.map((e) => `<tr><td>${e.name}</td><td>${signed(e.hits, 1)}</td></tr>`).join('')}</tbody></table>
    <p>Two areas near Kamchatka in July–September 2025 contributed ${concentration.top.reduce((v, w) => v + w.nats, 0).toFixed(1)} of ${nats.toFixed(1)} net nats. We identified these clusters after scoring.</p>`
        : ''
    }
    <p>All fits use ${count(t.info.locations)} USGS M4+ epicenters since 1900 and ${count(t.info.ancient)} earlier reports from NOAA. Early coverage is uneven. Each cell spans about ${Math.round(t.info.km)} km.</p>
    <p>The test years were previously studied. The maps stayed fixed throughout the replay. A hit says only where an epicenter fell.</p>
    ${question === 'first' ? '<p><a href="./data/footprint-diagnosis.json" download>First fit analysis ↓</a> · <a href="./data/footprint-attribution.json" download>Attribution ↓</a></p>' : ''}
    <p><a href="./data/${question === 'transport' ? 'direction-diagnosis' : prefix + '-score'}.json" download>Scores ↓</a> · <a href="./data/${prefix}-model.json" download>Model ↓</a> · <a href="./data/${prefix}.bin" download>Maps ↓</a>${right === 'transportMuted' ? ' · <a href="./data/residual-ablations.bin" download>Muted maps ↓</a>' : ''} · <a href="./data/${adaptive || density || mixture || frontier || residual || stable ? 'direct' : prefix}-volume.json" download>3D fit ↓</a></p>`
}

export function explainOutcome(t: Trial, question: Question, other: boolean, event: Quake) {
  const { scores: s, left, right } = comparison(t, question)
  const source = other ? right : left
  const r = t.maps[source]
  const i = r.layer.cells.index(event.lat, event.lon)
  const hit = r.layer.outcomes.get(event)
  const block = document.createElement('div')
  block.className = 'test-outcome ' + (hit ? 'hit' : 'miss')
  const ratio = t.maps[left].probability[i] / t.maps[right].probability[i]
  block.innerHTML = `<b>${hit ? 'Hit' : 'Miss'} · ${labels[source]}</b>
    <p>Rank ${count(r.rank[i])} of ${count(s.cells)}. The top ${count(s.selected)} cells count as hits.</p>
    <p>${labels[left]} gave this cell ${ratio < 0.01 ? 'under 0.01' : ratio.toFixed(Math.abs(ratio - 1) < 0.005 ? 5 : 2)}× the probability assigned by ${labels[right]}.</p>
    <div class="test-ranks">${[left, right].map((k) => `<span class="${t.maps[k].layer.outcomes.get(event) ? 'hit' : 'miss'}">${labels[k]} <b>#${count(t.maps[k].rank[i])}</b></span>`).join('')}</div>`
  if (left === 'stable') block.innerHTML += stableDetail(t, i)
  if (left === 'residual') block.innerHTML += directionDetail(t.stable.direction, i) + residualDetail(t, i)
  if (left === 'frontier') block.innerHTML += frontierDetail(t, i)
  if (left === 'mixture') block.innerHTML += mixtureDetail(t, i)
  if (left === 'density' || question === 'activity') block.innerHTML += densityDetail(t, i)
  if (left === 'adaptive') block.innerHTML += trustDetail(t, i)
  if (left === 'direct') block.innerHTML += shapeChange(t, event, i)
  if (left === 'trained') {
    const effects = explain(t.discovery, t.signal.features(i), t.signal.normalizer)
    const max = Math.max(0.001, ...effects.map((e) => Math.abs(e.term)))
    block.innerHTML += `<details><summary>How Makoto changed this cell</summary><p>Trained 3D vs history · log probability</p>
     ${effects.map(({ name, term }) => `<div class="test-effect"><span>${name}</span><i style="width:${(Math.abs(term) * 49) / max}%;${term > 0 ? 'left' : 'right'}:50%"></i><span>${signed(term, 3)}</span></div>`).join('')}
     <p>Each bar averages the change across all orders of adding the five inputs, starting at their training means. The global offset includes normalization. The bars describe the model’s calculation.</p></details>`
  }
  $('place').after(block)
}

export function names(t: Trial, q: Question) {
  const { left, right } = t.pairs[q]
  return [labels[left], labels[right]]
}
