// The map and explanations use the issued probabilities and coefficients.
// Only the retrospective summaries below use the two replay years.
import { count, type Quake } from './catalog.ts'
import { trustOverlay } from './backtest-layer.ts'
import type { Test, Trial } from './footprint.ts'
import type { Cells } from './outlook.ts'

interface Check {
  validation: { events: number; hits: number; history: number; direct: number; gain: number; score: number }
}
interface Branch {
  steps: number
  gate: { bias: number }
  trace: Check[]
  pairs: { issue: number; fittedThrough: number; events: number }[]
}
export interface TrustModel {
  geometry: Branch
  constantDepth: Branch
  groups: string[]
  issue: number
  validationThrough: number
}
interface Delta {
  nats: number
  gain: number
  historyHits: number
  difference: number
}
interface Summary {
  events: number
  meanTrust: number
  hits: number
  againstHistory: Delta
  againstDirect: Delta
  againstConstantDepth: Delta
}
export interface TrustScores {
  againstHistory: Test
  againstDirect: Test
  againstConstantDepth: Test
  againstDirectDepth: Test
  againstPreviousDepth: Test
  againstPrevious: Test
  diagnostics: {
    kamchatka: Summary
    remaining: Summary
    bands: (Summary & { low: number; high: number })[]
  }
}
interface ComponentChange {
  initial: { lengthKm: number }
  direct: { lengthKm: number }
  initialShareToCell: number
  directShareToCell: number
}
interface Area {
  events: number
  directMinusNats: { initial: number; history: number }
}
export interface Kamchatka {
  all: Area
  firstPerCell: Area
  shapeNats: { length: number; width: number; thickness: number; heightAndTilt: number; curvature: number }
  byCell: {
    id: number
    events: number
    nats: number
    largest?: { id: string; mag: number }
    largestSourceOfLoss?: ComponentChange
    lat: number
    lon: number
  }[]
}

export function inKamchatka(e: Quake) {
  return (
    e.time >= '2025-07' &&
    e.time < '2025-10' &&
    e.lat >= 45 &&
    e.lat < 55 &&
    e.lon >= 155 &&
    e.lon < (e.lat < 50 ? 160 : 165)
  )
}

export function trustData(
  cells: Cells,
  bytes: ArrayBuffer,
  factors: ArrayBuffer,
  model: TrustModel,
  scores: TrustScores,
  analysis: Kamchatka,
  masks: Uint8Array[],
) {
  const n = cells.n,
    k = model.groups.length
  if (
    bytes.byteLength !== 12 * n ||
    factors.byteLength !== 4 * (k + 1) * n ||
    k !== 6 ||
    model.issue !== 2024 ||
    model.validationThrough !== 2023 ||
    analysis.all.events !== scores.diagnostics.kamchatka.events
  )
    throw new Error('Inconsistent trust model')
  const raw = new DataView(bytes)
  const weights = Float32Array.from({ length: n }, (_, i) => raw.getFloat32(4 * (2 * n + i), true))
  const view = new DataView(factors)
  const parts = (i: number) =>
    model.groups.map((name, j) => ({ name, term: view.getFloat32(4 * (k * i + j), true) }))
  const support = Uint8Array.from({ length: n }, (_, i) => Number(masks.some((mask) => mask[i])))
  return { weights, parts, model, scores, analysis, overlay: trustOverlay(cells, weights, support) }
}

const signed = (n: number, digits = 0) => (n > 0 ? '+' : '') + n.toFixed(digits)
const pct = (n: number) => (100 * n).toFixed(1) + '%'
const fmt = (n: number) => n.toFixed(1)
export function trustTraining(t: Trial) {
  const { model, scores } = t.trust
  const b = model.geometry
  const chosen = b.trace[b.steps].validation
  const n = b.pairs.filter((p) => p.issue <= 2014).reduce((s, p) => s + p.events, 0)
  return `<p>Each cell gets a weight from 0% for history alone to 100% for Direct 3D. We apply that fraction of the 3D change in log probability, then normalize the whole globe.</p>
    <p>Makoto learned from ${count(n)} events in 2002–15. Each map used only earlier records. The rule uses 26 inputs including past local errors, clustering, depth coverage and shape. It has no region names or coordinates.</p>
    <p>We stopped at update ${b.steps} using ${count(chosen.events)} validation events in 2016–23. Validation gained ${chosen.hits - chosen.history} hits and ${chosen.gain.toFixed(4)} nats per event over history. The score adds log gain to the change in hit rate. We refitted through 2023. The matched 30 km control learned its own weights in ${model.constantDepth.steps} updates.</p>
    <p>2024–25 results by geometry weight</p>
    <table><thead><tr><th>Weight</th><th>Events</th><th>Δ hits</th><th>Δ log</th></tr></thead><tbody>
    ${scores.diagnostics.bands.map((v) => `<tr><td>${Math.round(100 * v.low)}–${Math.round(100 * v.high)}%</td><td>${count(v.events)}</td><td>${signed(v.againstHistory.difference)}</td><td>${v.events ? signed(v.againstHistory.gain, 3) : '—'}</td></tr>`).join('')}
    </tbody></table>
    <p>Differences compare Adaptive 3D to history, in hits and nats per event. The weights describe how much of a correction to use. They do not estimate the chance of a quake.</p>
    <p><a href="./data/trust-factors.bin" download>Cell contributions ↓</a> · <a href="#backtest?compare=shape&cut=tonga">Inspect the 3D fit →</a></p>`
}

export function kamchatkaReport(t: Trial, local: boolean) {
  const {
    analysis: a,
    scores: {
      diagnostics: { kamchatka: k },
    },
  } = t.trust
  const c = a.byCell[0],
    p = c.largestSourceOfLoss!
  const v = a.shapeNats
  const rows: [string, number][] = [
    ['Length', v.length],
    ['Width', v.width],
    ['Thickness', v.thickness],
    ['Height and tilt', v.heightAndTilt],
    ['Curvature', v.curvature],
  ]
  return `<p>July–September 2025 · ${k.events} M4.8+ events clustered in just ${a.byCell.length} cells across three 5° regions. We identified the regions after scoring Direct 3D.</p>
    ${local ? '<p><a href="#backtest?compare=ungated">Return to global scores →</a></p>' : '<p><a href="#backtest?compare=ungated&case=kamchatka">Isolate the sequence →</a></p>'}
    <p>Reshaping kept the same ${k.againstDirect.historyHits} hits but cost ${fmt(-a.all.directMinusNats.initial)} nats. Longer components spread probability out of busy cells. With only one event per cell, the loss was ${(-a.firstPerCell.directMinusNats.initial).toFixed(2)} nats.</p>
    <table><thead><tr><th>Change in shape</th><th>Total nats</th></tr></thead><tbody>
    ${rows.map(([name, value]) => `<tr><td>${name}</td><td>${signed(value, 2)}</td></tr>`).join('')}</tbody></table>
    <p>We averaged the effect of each change over every order of applying the five changes, with component weights fixed.</p>
    <p>At ${c.lat.toFixed(2)}°N, ${c.lon.toFixed(2)}°E one component stretched from ${fmt(p.initial.lengthKm)} to ${fmt(p.direct.lengthKm)} km. The share of its probability in this cell fell from ${pct(p.initialShareToCell)} to ${pct(p.directShareToCell)}. The cell saw ${c.events} events.</p>
    <p><a href="#backtest/${c.largest!.id}?compare=ungated">Inspect the worst cell →</a> · <a href="#backtest/us6000qw60?compare=shape">M8.8 cell →</a></p>
    <p>In another cell, Makoto retained only ${pct(t.trust.weights[64841])} of the correction. Rank fell from ${count(t.maps.direct.rank[64841])} to ${count(t.maps.adaptive.rank[64841])}, below the 3,667-cell cutoff. <a href="#backtest/us6000qwd8?compare=ungated&case=kamchatka">Inspect one of the 13 misses →</a></p>
    <p>Makoto used ${pct(k.meanTrust)} of the geometry correction on average across these events. Adaptive 3D caught ${k.hits}. Its log score changed by ${signed(k.againstDirect.nats, 2)} total nats vs Direct 3D and ${signed(k.againstHistory.nats, 2)} vs history.</p>
    <p><a href="./data/kamchatka-diagnosis.json" download>Cell analysis ↓</a></p>`
}

export function trustDetail(t: Trial, i: number) {
  const { model, parts, weights } = t.trust
  const factors = [{ name: 'Intercept', term: model.geometry.gate.bias }, ...parts(i)]
  const largest = Math.max(...factors.map((x) => Math.abs(x.term)), 0.01)
  const before = t.maps.history.probability[i],
    ratio = t.maps.direct.probability[i] / before
  const final = t.maps.adaptive.probability[i] / before
  const cell = t.trust.analysis.byCell.find((c) => c.id === i)
  return `<div class="trust-weight"><span>Geometry weight</span><b>${pct(weights[i])}</b></div>
    <div class="trust-track"><i style="left:${pct(weights[i])}"></i></div>
    <details><summary>Why this weight?</summary>
    <p>Relative to history, Direct 3D changed this cell by ${signed(100 * (ratio - 1), 1)}%. After weighting and global normalization the change was ${signed(100 * (final - 1), 1)}%.</p>
    ${factors.map(({ name, term }) => `<div class="test-effect trust-term"><span>${name}</span><i style="width:${(Math.abs(term) * 49) / largest}%;${term > 0 ? 'left' : 'right'}:50%"></i><span>${signed(term, 2)}</span></div>`).join('')}
    <p>Positive terms favor geometry. Negative terms favor history. Makoto adds the terms, then applies a logistic function. These terms explain the weight. They cannot establish a physical cause.</p>
    ${cell ? `<p>In the three Kamchatka blocks, ${cell.events} events fell here in July–September 2025. Changing shape alone contributed ${signed(cell.nats, 2)} nats.</p>` : ''}
    </details>`
}
