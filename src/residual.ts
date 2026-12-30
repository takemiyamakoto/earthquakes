// The model's two adjustments precede projection. Each hit, rank and
// log score below comes from the same final spatial distribution.
import { count } from './catalog.ts'
import type { Question, Trial } from './footprint.ts'
import type { FrontierScores } from './frontier.ts'

export interface ResidualModel {
  issue: number
  through: number
  minimum: number
  area: number
  bands: number
  effects: string[]
  order: string[]
  trainingThrough: number
  validationThrough: number
  trainingTargetsAtIssue: number
  trainingEvents: number
  validationEvents: number
  refitEvents: number
  validation: { hits: number; events: number; combinedHits: number; gain: number }
}

interface Example {
  cell: number
  id: string
  events: number
}
export interface ResidualDiagnosis {
  mapsSha256: string
  swaps: number
  disagreements: {
    id: string
    time: string
    place: string
    cell: number
    before: number
    after: number
    muted: number
    hits: number
  }[]
  samples: Record<string, { events: number; gain: number; maskGain: number; intensityGain: number }>
}
export interface ResidualScores extends FrontierScores {
  mapsSha256: string
  examples: Record<
    string,
    { gainedCells: number; lostCells: number; gained: Example | null; lost: Example | null }
  >
  supplement: {
    variants: Record<string, { historyHits: number; gain: number; beatsBoth: boolean }>
    directionalShuffles: { count: number; wins: number }
  }
}
export interface CombinedDiagnosis {
  cells: number
  selected: number
  area: number
  validation: { events: number; frontierHits: number; combinedHits: number; gain: number }
  exchanges: { cells: number; occupiedGained: number; occupiedLost: number }
  samples: Record<
    string,
    {
      events: number
      frontierHits: number
      combinedHits: number
      gained: number
      lost: number
      gain: number
      maskGain: number
      intensityGain: number
      geometryHits: number
      geometryGain: number
    }
  >
  examples: Record<
    string,
    Example & { logTotal: number; months: number; combinedRank: number; frontierRank: number }
  >
  geometry: Record<string, { hits: number; gain: number }>
  intervals: { hitRateInterval: [number, number]; interval: [number, number] }
}
export const signed = (n: number, digits = 0) =>
  n && Math.abs(n) < 0.5 * 10 ** -digits ? '≈ 0' : (n > 0 ? '+' : '') + n.toFixed(digits)
export const row = (label: string, hits: number, gain: number) =>
  `<tr><td>${label}</td><td>${signed(hits)}</td><td>${signed(gain, 6)}</td></tr>`
export const table = (heading: string, rows: string) =>
  `<table><thead><tr><th>${heading}</th><th>Δ hits</th><th>Δ log</th></tr></thead><tbody>${rows}</tbody></table>`
const eventLink = (e: Example, q: Question, label: string) =>
  `<a href="#backtest/${encodeURIComponent(e.id)}?compare=${q}">${label}</a>`

export function residualTraining(t: Trial) {
  const m = t.residual.model
  const v = m.validation
  return `<p>Combined keeps the top 5% of cells from Incremental depth. It changes the probabilities from Depth stats just enough to preserve that selection.</p>
  <p>Makoto learns two corrections from earlier errors. One adjusts how much probability each cell receives. The other adjusts which cells make the top 5%. The final map gives both scores.</p>
  <p>Makoto compares spreading past activity along the fitted 3D sheets with spreading it equally in every direction. It also checks sheet orientation, recurring activity and whether the same correction helped across earlier two-year periods. A correction shrinks toward zero when periods disagree.</p>
  <p>Training used ${count(m.trainingEvents)} events through ${m.trainingThrough}. On ${count(v.events)} validation events in ${m.trainingThrough + 1}–${String(m.validationThrough).slice(-2)}, Residual 3D caught ${count(v.hits)} and Combined caught ${count(v.combinedHits)}. The log score changed by ${signed(v.gain, 6)} nats/event.</p>
  <p>Makoto refitted on ${count(m.refitEvents)} events through ${m.validationThrough}. The map stayed fixed for both replay years. Fitted shapes cannot establish a cause or event time.</p>
  <p><a href="#backtest?compare=residual&amp;cut=tonga">See the 3D fit at Tonga →</a> · <a href="./data/residual-effects.bin" download>Cell adjustments ↓</a></p>`
}

const links: Record<string, [Question, string]> = {
  starting: ['residual', 'Combined'],
  frontier: ['residual-frontier', 'Frontier'],
  noGeometry: ['residual-plain', 'No new 3D'],
  muted: ['residual-muted', '3D terms muted'],
  fixed: ['residual-fixed', 'Fixed 30 km'],
  incremental: ['residual-incremental', 'Incremental depth'],
  depthOnly: ['residual-stats', 'Depth stats'],
  history: ['residual-history', 'History'],
}
export function residualSummary(t: Trial, q: Question) {
  const c = t.residual.scores.comparisons
  if (q === 'residual') {
    const line = (name: string, hits: number, log: number) =>
      `<tr><td>${name}</td><td>${count(hits)}</td><td>${log.toFixed(6)}</td></tr>`
    const rows = ['starting', 'frontier', 'noGeometry']
      .map((k) => {
        const [route, label] = links[k]
        return line(
          `<a href="#backtest?compare=${route}">${label}</a>`,
          c[k].historyHits,
          c[k].historyLogScore,
        )
      })
      .join('')
    return `<table class="frontier-board" aria-label="Global hits and mean log probability per event">
      <thead><tr><th>2024–25</th><th>Hits</th><th>Mean log</th></tr></thead>
      <tbody>${line('Residual 3D', c.starting.hits, c.starting.logScore)}${rows}</tbody></table>
      <p class="test-summary">Higher mean log score than all ${t.residual.scores.groups.baselines.count} earlier maps. Combined caught ${c.starting.historyHits - c.starting.hits} more events. Both differences are uncertain.</p>`
  }
  const notes: Partial<Record<Question, string>> = {
    'residual-frontier':
      'Frontier modeled active months and repeats. <a href="#backtest?compare=frontier-initial">Compare it with Combined →</a>',
    'residual-fixed':
      'Makoto fits the starting maps and corrections again with every eligible depth set to 30 km.',
    'residual-plain':
      'Makoto retrains without the new geometry terms. Both models keep the geometry already in Combined.',
    'residual-muted':
      'This check turns off the new geometry terms after training. The earlier maps and all learned coefficients stay fixed.',
    'residual-incremental': 'Incremental depth provides the original top 5% selection for Combined.',
    'residual-stats':
      'Depth stats supplies the initial probabilities. It learns from activity and depth summaries.',
    'residual-history':
      'History uses past epicenters. Residual 3D also uses historical depths and fitted sheets.',
  }
  return notes[q] ? `<p class="test-summary">${notes[q]}</p>` : ''
}

export const names: Record<string, string> = {
  frontierFixed: 'Frontier 30 km',
  frontierPlain: 'Frontier without 3D',
  mixture: 'Mixture',
  mixtureFixed: 'Mixture 30 km',
  mixtureWithout: 'Mixture without 3D',
  uniform: 'Equal weights',
  global: 'Global weights',
  density: 'Density 3D',
  densityFixed: 'Density 30 km',
  activity: 'Activity',
  network: 'Connected 3D',
  networkFixed: 'Connected 30 km',
  networkLocal: 'Local 3D',
  networkActivity: 'Network activity',
  robust: 'Robust 3D',
  robustHistory: 'Robust history',
  robustFixed: 'Robust 30 km',
  trust: 'Adaptive 3D',
  trustFixed: 'Adaptive 30 km',
  direct: 'Direct 3D',
  directFixed: 'Direct 30 km',
  directInitial: 'Initial shape',
  discovery: 'Trained 3D',
  discoveryFixed: 'Earlier 30 km',
  footprint: 'First 3D fit',
  conditional: 'Conditional 3D',
  conditionalHistory: 'Conditional history',
  conditionalFixed: 'Conditional 30 km',
  conditionalSummary: 'Conditional stats',
  conditionalHorizontal: 'Horizontal only',
  conditionalUngated: 'Equal experts',
  conditionalMuted: 'Muted shape',
  directional: 'Directional 3D',
  directionalHistory: 'Regional history',
  directionalFixed: 'Regional 30 km',
  directionalSummary: 'Regional stats',
  coarseOnly: 'Regional only',
  localOnly: 'Within region',
  quarterStep: 'Quarter step',
}
// Use the recorded epicenter label only for display, after scoring.
export function residualChanges(t: Trial, q: 'stable' | 'residual' = 'residual') {
  const { samples: s, swaps, disagreements: events } = t[q].changes
  const label = q === 'stable' ? 'Stable 3D' : 'Residual 3D'
  const { diagnosis } = t.residual
  const rows = events
    .map((e) => {
      const region = e.place
        .split(', ')
        .pop()!
        .replace(' region', '')
        .replaceAll('&', '&amp;')
        .replaceAll('<', '&lt;')
      const name = region + ' · ' + e.time.slice(2, 7)
      return `<tr><td><a href="#backtest/${encodeURIComponent(e.id)}?compare=${q}">${name}</a></td><td>${count(e.before)}</td><td class="${e.hits > 0 ? 'hit' : 'miss'}">${count(e.after)}</td></tr>`
    })
    .join('')
  const total = (key: string) => signed(s[key].gain * s[key].events, 2)
  return `<p>${label} exchanged ${swaps} cells with Combined. These ${events.length} events crossed the hit cutoff at rank ${count(diagnosis.selected)}. Select a place to inspect its cell.</p>
  <table aria-label="Cell ranks for earthquakes whose hit status changed"><thead><tr><th>Place · YY-MM</th><th>Combined</th><th>3D</th></tr></thead><tbody>${rows}</tbody></table>
  <p>Changing the selection cost ${(-s.all.maskGain).toFixed(6)} nats/event. Changing intensities gained ${s.all.intensityGain.toFixed(6)}. The calculation averages both orders of replacement.</p>
  <p>The ${count(s.bothHit.events)} events both maps caught contributed ${total('bothHit')} total nats, their ${count(s.bothMiss.events)} shared misses ${total('bothMiss')} and the disagreements ${total('changed')}. The net change was ${total('all')} nats.</p>
  <p><a href="./data/${q}-diagnosis.json" download>Download changes ↓</a></p>`
}

export function residualScores(t: Trial) {
  const { comparisons: c, groups: g, examples, supplement } = t.residual.scores
  const b = g.baselines
  const compare = (k: string, label: string) => row(label, c[k].hits - c[k].historyHits, c[k].gain)
  const main = Object.entries(links)
    .map(([k, [q, label]]) => compare(k, `<a href="#backtest?compare=${q}">${label}</a>`))
    .join('')
  const others = Object.keys(c)
    .filter((k) => k in names)
    .map((k) => compare(k, names[k]))
    .join('')
  const extra = Object.entries(supplement.variants)
    .map(([k, v]) => row(names[k], c.starting.hits - v.historyHits, v.gain))
    .join('')
  const shuffle = [g.robustShuffles, g.conditionalShuffles]
  const sum = (field: 'count' | 'wins') => shuffle.reduce((n, s) => n + s[field], 0)
  const ex = examples.starting
  const keyCell = (e: Example | null, label: string) =>
    e
      ? eventLink(e, 'residual', label + ' · ' + count(e.events) + (e.events === 1 ? ' event' : ' events'))
      : ''
  const inspect = [keyCell(ex.gained, 'Largest gain'), keyCell(ex.lost, 'Largest loss')]
    .filter(Boolean)
    .join('<br>')
  const d = supplement.directionalShuffles
  const changes = examples.muted
  const geometry =
    changes.gained && changes.lost
      ? `<p>With the same coefficients, switching on the new 3D terms recovered a hit in ${eventLink(changes.gained, 'residual-muted', 'western China')} and lost one ${eventLink(changes.lost, 'residual-muted', 'off New Zealand')}. Against a separate refit without those terms, 3D gained ${count(c.noGeometry.hits - c.noGeometry.historyHits)} hits and ${signed(c.noGeometry.gain, 6)} nats/event.</p>`
      : ''
  return `<p>Residual 3D beat ${b.wins} of ${b.count} earlier maps on both measures. It beat ${b.hitWins} on hits and ${b.logWins} on log score. Ties do not count as wins.</p>
    <p>Residual 3D minus each comparison, in hits and nats per event. Higher is better.</p>
    ${table('2024–25', main)}
    ${inspect ? `<p>Against Combined, ${ex.gainedCells} occupied cells moved in and ${ex.lostCells} moved out. Examples chosen after scoring.</p><p>${inspect}</p>` : ''}
    ${geometry}
    <p>After scoring, we also muted each geometry block separately. Keeping only the earlier 3D features alongside activity and depth gave 5,711 hits and a mean log score of −8.195622. Keeping only the directional features alongside activity and depth gave 5,709 and −8.196469. Neither was used to choose the forecast.</p>
    <p>Counting one event per cell each month changes the log difference against Combined to ${signed(c.starting.firstPerMonth.gain, 6)} nats/event. Repeated events account for the overall gain.</p>
    <details><summary>Other forecasts and controls</summary>
    <p>Including the three new controls, ${g.regular.wins} of ${g.regular.count} comparisons favored Residual 3D on both scores. Both 95% intervals favored it in ${g.regular.positiveIntervals} comparisons.</p>
    ${table('Other maps', others)}
    <p>Residual 3D beat ${sum('wins')} of ${sum('count')} shuffled-depth maps on both scores.</p>
    <p>Three additional directional variants and ${count(d.count)} shuffles have published scores only. Residual 3D beat ${count(d.wins)} of those shuffles on both measures.</p>
    ${table('Extra variants', extra)}
    <p>The Transfer study finished later. On the same global test Residual 3D beat its four main maps, three variants and 979 of 999 shuffles on both measures. These results are separate from the original ${b.count} comparisons.</p>
    </details>`
}

export function residualDetail(t: Trial, i: number) {
  const { effects, diagnosis } = t.residual
  const pct = (j: number) => signed(100 * Math.expm1(effects[j * diagnosis.cells + i]), 2) + '%'
  const { residual, starting, residualPlain, muted } = t.maps
  return `<details><summary>What did the new geometry add?</summary>
    <div class="test-shifts"><span>Intensity from 3D</span><b>${pct(2)}</b><span>Ranking score from 3D</span><b>${pct(3)}</b></div>
    <p>Changes from switching on the new 3D terms with the same coefficients. These scores come before global normalization and the final ranking adjustment.</p>
    <div class="test-shifts"><span>3D terms muted</span><b>#${count(muted.rank[i])}</b><span>Refit without new 3D</span><b>#${count(residualPlain.rank[i])}</b><span>Residual 3D</span><b>#${count(residual.rank[i])}</b></div>
    </details><details><summary>How did Combined change?</summary>
    <div class="test-shifts"><span>Intensity correction</span><b>${pct(0)}</b><span>Ranking correction</span><b>${pct(1)}</b></div>
    <p>After normalization and the cutoff adjustment this cell went from rank #${count(starting.rank[i])} to #${count(residual.rank[i])}. A hit needs rank #${count(diagnosis.selected)} or better. The percentages describe model adjustments only.</p>
    </details>`
}

export function combinedReport(t: Trial) {
  const { exchanges: x, examples: e, samples: s, intervals, geometry, validation: v } = t.residual.diagnosis
  const a = s.all
  const link = (key: string, label: string) => eventLink(e[key], 'frontier-initial', label)
  const samples = [
    ['2024–25', a],
    ['2024', s['2024']],
    ['2025', s['2025']],
    ['First in month', s.firstPerMonth],
    ['Repeats', s.repeats],
    ['Excl. 10 km', s.withoutTen],
  ] as const
  const rows = samples.map(([label, r]) => row(label, r.frontierHits - r.combinedHits, r.gain)).join('')
  const loss = e.largestLogLoss
  return `<p>Frontier gained ${count(v.frontierHits - v.combinedHits)} hits and ${signed(v.gain, 6)} nats/event over Combined in 2016–23 validation. It lost on both measures in the replay.</p>
    <p><a href="#backtest?compare=frontier-initial">Compare Frontier with Combined →</a></p>
    <p>Frontier exchanged ${x.cells} of Combined’s ${count(t.residual.diagnosis.selected)} cells. It gained ${a.gained} hits in ${x.occupiedGained} occupied cells and lost ${a.lost} in ${x.occupiedLost}. See the ${link('largestGain', 'Mid-Atlantic Ridge')} and ${link('largestLoss', 'Severnaya Zemlya')}.</p>
    <p>Frontier minus Combined, in hits and nats per event. First means the first event in each cell per UTC month.</p>
    ${table('Sample', rows)}
    <p>Frontier gained ${(s.firstPerMonth.events * s.firstPerMonth.gain).toFixed(2)} nats on first events and lost ${(-s.repeats.events * s.repeats.gain).toFixed(2)} on repeats. In one ${link('largestLogLoss', 'Kamchatka cell')}, both caught all ${loss.events} events. Frontier assigned less probability there, costing ${(-loss.logTotal).toFixed(2)} nats. Excluding that cell reverses the overall log difference.</p>
    <p>Of the ${signed(a.gain, 6)} nats/event overall, changing the selected cells accounted for ${signed(a.maskGain, 6)} and changing intensity for ${signed(a.intensityGain, 6)}. We averaged both orders of replacement. The 95% block interval for mean log gain runs from ${signed(intervals.interval[0], 5)} to ${signed(intervals.interval[1], 5)}.</p>
    <p>Turning on Frontier’s geometry terms after training added ${geometry.all.hits} hits. Counting only the first event per cell each month changed that to ${signed(s.firstPerMonth.geometryHits)}. Examples and the excluded cell were chosen after scoring.</p>
    <p><a href="./data/combined-diagnosis.json" download>Combined analysis ↓</a></p>`
}
