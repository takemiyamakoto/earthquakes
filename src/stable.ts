// The two adjustments below are applied before normalization and projection.
// All reported comparisons use the resulting single map.
import { count } from './catalog.ts'
import type { Question, Trial } from './footprint.ts'
import { names, table, row, signed, type ResidualModel, type ResidualScores } from './residual.ts'

interface PairResult {
  hits: number
  combinedHits: number
  activeHits: number
  combinedActive: number
  events: number
  netLog: number
}
export interface StableModel extends ResidualModel {
  calibration: number[]
  validation: ResidualModel['validation'] & {
    full: PairResult
    pairs: { issue: number; full: PairResult }[]
  }
}
export interface StableScores extends ResidualScores {
  supplement: ResidualScores['supplement'] & {
    transferVariants: ResidualScores['supplement']['variants']
    transferShuffles: ResidualScores['supplement']['directionalShuffles']
  }
}
const choices: Record<string, [Question, string]> = {
  starting: ['stable', 'Combined'],
  residual: ['stable-residual', 'Residual 3D'],
  frontier: ['stable-frontier', 'Frontier'],
  noGeometry: ['stable-plain', 'No new 3D'],
  muted: ['stable-muted', '3D terms muted'],
  fixed: ['stable-fixed', 'Fixed 30 km'],
  incremental: ['stable-incremental', 'Incremental depth'],
  depthOnly: ['stable-stats', 'Depth stats'],
  history: ['stable-history', 'History'],
  transportMuted: ['stable-direct', 'Direction muted'],
}
const others: Record<string, string> = {
  ...names,
  residualFixed: 'Residual 30 km',
  residualPlain: 'Residual without 3D',
  residualMuted: 'Residual muted',
  transfer: 'Transfer 3D',
  transferFixed: 'Transfer 30 km',
  transferHistory: 'Transfer history',
  transferSummary: 'Transfer stats',
  directTermsMuted: 'Direct terms muted',
}
const link = (key: string) => `<a href="#backtest?compare=${choices[key][0]}">${choices[key][1]}</a>`

export function stableSummary(t: Trial, q: Question) {
  const {
    comparisons: c,
    groups: { baselines: b },
  } = t.stable.scores
  if (q === 'stable') {
    const line = (label: string, h: number, s: number) =>
      `<tr><td>${label}</td><td>${count(h)}</td><td>${s.toFixed(6)}</td></tr>`
    const rows = ['starting', 'residual', 'noGeometry']
      .map((k) => line(link(k), c[k].historyHits, c[k].historyLogScore))
      .join('')
    return `<table class="frontier-board" aria-label="Global hits and mean log probability per event">
    <thead><tr><th>2024–25</th><th>Hits</th><th>Mean log</th></tr></thead>
    <tbody>${line('Stable 3D', c.starting.hits, c.starting.logScore)}${rows}</tbody></table>
    <p class="test-summary">Stable 3D beat <strong>${b.logWins} of ${b.count}</strong> earlier maps on log score and <strong>${b.wins}</strong> on both. <a href="#backtest?compare=stable-muted">Muting the new 3D terms</a> tied hits and slightly improved log score.</p>`
  }
  const text: Partial<Record<Question, string>> = {
    'stable-residual':
      'Residual 3D spread past activity along fitted sheets. Stable 3D compares the depth and spread of those sheets at two scales.',
    'stable-frontier':
      'Frontier estimated active months and repeats. Stable 3D learns corrections to Combined.',
    'stable-plain':
      'Makoto retrains the correction without the new 3D features. Both maps retain the geometry already used by Combined.',
    'stable-muted':
      'The trained coefficients stay fixed. This check switches off the extra geometry terms and recalculates each cell’s rank.',
    'stable-fixed': 'The control refits the model with every eligible historical depth set to 30 km.',
    'stable-incremental':
      'Incremental depth supplies the initial ranking. Combined keeps the same top cells.',
    'stable-stats': 'Depth stats supplies the initial probability in each cell.',
    'stable-history':
      'History uses earlier epicenters. Stable 3D also uses historical depth and fitted shape.',
    'stable-direct':
      'A retrospective check of Residual 3D with directional terms off. <a href="#backtest?compare=transport">Isolate direction →</a>',
  }
  return `<p class="test-summary">${text[q]}</p>`
}

export function stableTraining(t: Trial) {
  const m = t.stable.model,
    v = m.validation
  const byPair = v.pairs
    .map(({ issue, full: x }) =>
      row(issue + '–' + String(issue + 1).slice(-2), x.hits - x.combinedHits, x.netLog / x.events),
    )
    .join('')
  return `<p>Combined uses Incremental depth to choose the top 5% and Depth stats to distribute probability. Makoto learns two corrections from earlier errors, one for probability and one for ranking.</p>
 <p>Makoto compares the same fitted 3D sheets at 30 and 100 km of horizontal smoothing. It measures depth agreement, thickness, bend and how often activity returns. The globe shows the earlier learned volume in blue. Both the initial and reshaped fits supply inputs.</p>
 <p>Each two-year period gets its own fit. Coefficients shrink when they disagree across periods. A downward ranking adjustment needs support from the probability estimate.</p>
 <p>Initial training used ${count(m.trainingEvents)} events in 2004–15. Each validation forecast uses only earlier data. Stable 3D caught ${count(v.hits)} of ${count(v.events)} versus ${count(v.combinedHits)} for Combined.</p>
 ${table('Validation', byPair + row('2016–23', v.hits - v.combinedHits, v.gain))}
 <p>One South Atlantic cell accounted for 55 of the 68 extra hits. The muted and retrained controls also caught those 55. Counting the first event per cell-month gave ${signed(v.full.activeHits - v.full.combinedActive)} net hits. We used these years to develop the method.</p>
 <p>The final fit used ${count(m.refitEvents)} targets through 2023. The forecast stayed fixed for both replay years. It cannot establish physical causes or future event times.</p>
 <p><a href="#backtest?compare=stable&amp;cut=tonga">Inspect Tonga in 3D →</a> · <a href="./data/stable-effects.bin" download>Cell adjustments ↓</a></p>`
}

export function stableScores(t: Trial) {
  const { comparisons: c, groups: g, examples, supplement: a } = t.stable.scores
  const b = g.baselines
  const compare = (k: string, label: string) => row(label, c[k].hits - c[k].historyHits, c[k].gain)
  const main = Object.keys(choices)
    .filter((k) => k !== 'transportMuted')
    .map((k) => compare(k, link(k)))
    .join('')
  const extra = Object.keys(c)
    .filter((k) => k in others && k !== 'directTermsMuted')
    .map((k) => compare(k, others[k]))
    .join('')
  const diagnostic =
    compare('transportMuted', link('transportMuted')) + compare('directTermsMuted', others.directTermsMuted)
  const supplement = (models: typeof a.variants) =>
    Object.entries(models)
      .map(([k, s]) => row(others[k], c.starting.hits - s.historyHits, s.gain))
      .join('')
  const x = examples.starting
  const examplesHtml = [x.gained, x.lost]
    .map((e, j) =>
      e
        ? `<a href="#backtest/${encodeURIComponent(e.id)}?compare=stable">${j ? 'Largest loss' : 'Largest gain'} · ${count(e.events)} ${e.events === 1 ? 'event' : 'events'} →</a>`
        : '',
    )
    .filter(Boolean)
    .join('<br>')
  const groups = [g.robustShuffles, g.conditionalShuffles, a.directionalShuffles, a.transferShuffles]
  const sum = (field: 'wins' | 'count') => groups.reduce((n, v) => n + v[field], 0)
  return `<p>Stable 3D beat ${b.wins} of ${b.count} baselines on both scores. It beat ${b.hitWins} on hits and ${b.logWins} on log score. Ties are excluded. Both 95% intervals favored it in ${b.positiveIntervals} cases.</p>
 <p>Stable 3D minus each map, in hits and nats per event. The fixed, muted and retrained models are additional controls.</p>
 ${table('Comparison', main)}
 <p>Turning on the new geometry terms with the other weights fixed gained ${c.muted.geometryOnly} hits and lost ${c.muted.historyOnly}. The log score changed by ${signed(c.muted.gain, 6)} nats/event. Neither the muted nor the retrained comparison shows a clear advantage for the extra geometry.</p>
 <p>Stable 3D exchanged ${t.stable.changes.swaps} cells with Combined. Only ${x.gainedCells} incoming cells had events, compared with ${x.lostCells} outgoing cells. The largest loss was on the southern East Pacific Rise. Examples selected after scoring.</p>
 <p>${examplesHtml}</p>
 <details><summary>Other forecasts and controls</summary>
 ${table('Other maps', extra)}
 <p>Two checks of the earlier Residual 3D model disabled one geometry block at a time after scoring. These are separate from the ${b.count} earlier maps.</p>
 ${table('Residual checks', diagnostic)}
 <p>Six more variants have published scores only. Stable 3D beat ${count(sum('wins'))} of ${count(sum('count'))} shuffled-depth maps on both measures across four studies.</p>
 ${table('Directional', supplement(a.variants))}${table('Transfer', supplement(a.transferVariants))}
 </details>`
}
export function stableDetail(t: Trial, i: number) {
  const { effects, direction } = t.stable
  const { stable, starting, stableMuted, stablePlain } = t.maps
  const pct = (j: number) => signed(100 * Math.expm1(effects[j * direction.cells + i]), 2) + '%'
  return `<details><summary>What did the 3D features change?</summary>
 <div class="test-shifts"><span>Intensity from 3D</span><b>${pct(2)}</b><span>Rank score from 3D</span><b>${pct(3)}</b></div>
 <p>Effect of enabling the new geometry terms with the same coefficients, before normalization and the cutoff adjustment.</p>
 <div class="test-shifts"><span>Combined</span><b>#${count(starting.rank[i])}</b><span>3D terms muted</span><b>#${count(stableMuted.rank[i])}</b><span>Refit without new 3D</span><b>#${count(stablePlain.rank[i])}</b><span>Stable 3D</span><b>#${count(stable.rank[i])}</b></div>
 <p>All features together changed the initial intensity by ${pct(0)} and the ranking score by ${pct(1)}. Other cells’ changes can move this cell across the cutoff.</p></details>`
}
