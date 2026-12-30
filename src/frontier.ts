// Explain one spatial forecast. The earlier leaders are compared separately
// and all changes of area or event weighting are retrospective diagnostics.
import { count } from './catalog.ts'
import type { Question, Test, Trial } from './footprint.ts'

export interface FrontierModel {
  order: string[]
  issue: number
  through: number
  bands: number
  area: number
  minimum: number
  details: string[]
  trainingThrough: number
  validationThrough: number
  trainingTargetsAtIssue: number
  trainingEvents: number
  validationEvents: number
  refitEvents: number
  probabilitySteps: number
  steps: number
  strength: number
  validation: {
    hits: number
    incrementalHits: number
    depthHits: number
    vsIncremental: number
    vsDepth: number
  }
}
interface Group {
  count: number
  wins: number
  hitWins: number
  logWins: number
  positiveIntervals: number
  mostHits: string[]
  bestLog: string[]
  hits: number
  logScore: number
}
export interface FrontierScores {
  comparisons: Record<string, Test & { logScore: number; historyLogScore: number }>
  groups: Record<string, Group>
}
interface LeaderSample {
  events: number
  incrementalHits: number
  depthHits: number
  depthLogGain: number
}
export interface LeaderDiagnosis {
  score: Test
  cells: number
  selected: number
  area: number
  validation: LeaderSample
  samples: Record<string, LeaderSample>
  stages: Record<string, { hits: number; firstPerMonthHits: number }>
  areaChecks: { area: number; incrementalHits: number; depthHits: number }[]
  groups: Record<
    string,
    {
      cells: number
      occupied: number
      events: number
      incrementalMass: number
      depthMass: number
      depthLogTotal: number
    }
  >
  examples: Record<string, { cell: number; id: string; events: number; depthLogTotal: number }>
  intervals: { incrementalHitRate: [number, number]; depthLogGain: [number, number] }
}

const signed = (value: number, digits = 0) =>
  value && Math.abs(value) < 0.5 * 10 ** -digits ? '≈ 0' : (value > 0 ? '+' : '') + value.toFixed(digits)
const row = (label: string, hits: number, gain: number) =>
  `<tr><td>${label}</td><td>${signed(hits)}</td><td>${signed(gain, 5)}</td></tr>`
const table = (title: string, rows: string) =>
  `<table aria-label="Frontier minus other maps in ${title}"><thead><tr><th>${title}</th><th>Δ hits</th><th>Δ log</th></tr></thead><tbody>${rows}</tbody></table>`

export function frontierTraining(t: Trial) {
  const m = t.frontier.model
  const v = m.validation
  const rank =
    m.strength === 0
      ? 'Validation kept the top 5% from Incremental depth unchanged.'
      : `Validation retained ${100 * m.strength}% of the learned ranking adjustment near the 5% cutoff.`
  return `<p>Makoto counts a month as active in a cell if at least one M4.8+ earthquake occurred there. It learns each cell’s share of active months worldwide and how many events to expect per active month. It multiplies the two and normalizes across Earth.</p>
    <p>Makoto learns from past errors using activity, reported depths and the thickness, dip and curvature of the 3D fit. It also learns how to adjust the ranking from Incremental depth.</p>
    <p>${rank} The final probabilities preserve the selected cells while minimizing the change in expected log loss.</p>
    <p>Training used ${count(m.trainingEvents)} events in 2004–15. Frontier caught ${count(v.hits)} of ${count(m.validationEvents)} in 2016–23 validation. Differences below are in hits and nats per event.</p>
    ${table('2016–23', row('Incremental depth', v.hits - v.incrementalHits, v.vsIncremental) + row('Depth stats', v.hits - v.depthHits, v.vsDepth))}
    <p>Makoto refitted on ${count(m.refitEvents)} events through 2023 using ${m.probabilitySteps} updates for intensity and ${m.steps} for ranking. The map stayed fixed for both replay years. These shapes cannot establish physical causes or event times.</p>
    <p><a href="#backtest?compare=frontier&amp;cut=tonga">Inspect the 3D fit at Tonga →</a> · <a href="./data/frontier-details.bin" download>Cell estimates ↓</a></p>`
}

export function frontierSummary(t: Trial, q: Question) {
  const { depthOnly: d, incremental: inc, initial: start } = t.frontier.scores.comparisons
  if (q === 'frontier' || q === 'frontier-stats') {
    const entry = (label: string, link: string, hits: number, log: number) =>
      `<tr><td><a href="#backtest?compare=${link}">${label}</a></td><td>${count(hits)}</td><td>${log.toFixed(5)}</td></tr>`
    return `<table class="frontier-board" aria-label="Global hits and mean log probability per earthquake">
       <thead><tr><th>2024–25</th><th>Hits</th><th>Mean log</th></tr></thead>
       <tbody><tr><td>Frontier</td><td>${count(inc.hits)}</td><td>${inc.logScore.toFixed(5)}</td></tr>
       ${entry('Incremental depth', 'frontier', inc.historyHits, inc.historyLogScore)}
       ${entry('Depth stats', 'frontier-stats', d.historyHits, d.historyLogScore)}
       ${entry('Combined', 'frontier-initial', start.historyHits, start.historyLogScore)}
       </tbody></table>`
  }
  const message: Partial<Record<Question, string>> = {
    'frontier-fixed':
      'The matched control relearns both parts of the forecast with eligible depths set to 30 km.',
    'frontier-plain':
      'Without geometry, Makoto starts with Network activity and Depth stats and removes the fitted shapes from training.',
    'frontier-initial':
      'Combined keeps the top cells from Incremental depth and fits the probabilities from Depth stats to that selection. It skips the new training.',
    'frontier-mix':
      'Mixture learned local weights for three maps. Frontier learns where activity recurs and how often events repeat.',
    'frontier-history':
      'History uses past epicenters. Frontier also learns from depth, repeating events and fitted geometry.',
  }
  return message[q] ? `<p class="test-summary">${message[q]}</p>` : ''
}

const links: Record<string, [Question, string]> = {
  incremental: ['frontier', 'Incremental depth'],
  depthOnly: ['frontier-stats', 'Depth stats'],
  fixed: ['frontier-fixed', 'Frontier 30 km'],
  noGeometry: ['frontier-plain', 'No geometry'],
  initial: ['frontier-initial', 'Combined'],
  mixture: ['frontier-mix', 'Mixture'],
  history: ['frontier-history', 'History'],
}
const names: Record<string, string> = {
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
  conditionalFixed: 'Conditional 30 km',
  conditionalHistory: 'Conditional history',
  conditionalSummary: 'Conditional stats',
  conditionalHorizontal: 'Horizontal only',
  conditionalUngated: 'Equal experts',
  conditionalMuted: 'Muted shape',
}

export function frontierScores(t: Trial) {
  const { comparisons: c, groups: g } = t.frontier.scores
  const score = (key: string, label: string) => row(label, c[key].hits - c[key].historyHits, c[key].gain)
  const main = Object.entries(links)
    .map(([key, [q, name]]) => score(key, `<a href="#backtest?compare=${q}">${name}</a>`))
    .join('')
  const others = Object.entries(names)
    .map(([key, name]) => score(key, name))
    .join('')
  const shuffled = [g.robustShuffles, g.conditionalShuffles]
  const sum = (field: 'wins' | 'count') => shuffled.reduce((n, s) => n + s[field], 0)
  const b = g.baselines
  return `<p>Frontier beat ${b.wins} of ${b.count} earlier forecasts on both measures. It beat ${b.hitWins} on hits and ${b.logWins} on log score. Ties are excluded from wins.</p>
    <p>The <a href="#backtest?compare=frontier-initial">Combined map</a> tied the highest hit count and had the best log score among the original Frontier comparisons. Neither difference from Frontier was clear.</p>
    <p>Frontier minus each comparison in hits and nats per event. Positive differences favor Frontier.</p>
    ${table('2024–25', main)}
    <details><summary>All other maps and controls</summary>
    ${table('Other maps', others)}
    <p>Across all ${g.regular.count} comparisons including the three new controls, Frontier beat ${g.regular.wins} on both measures. Both 95% intervals favored Frontier in ${g.regular.positiveIntervals} comparisons.</p>
    <p>Separately, Frontier beat ${sum('wins')} of ${sum('count')} shuffled-depth maps on both measures. The score download includes each shuffle.</p>
    <p>A separate directional study finished after this comparison was frozen. On the same static test, Frontier beat all seven named variants and 983 of 999 shuffled maps on both measures.</p></details>`
}

export function frontierDetail(t: Trial, i: number) {
  const { occupancy, intensity, ranking, geometryTerms } = t.frontier
  const delta = (channel: number) => signed(100 * Math.expm1(geometryTerms[3 * i + channel]), 2) + '%'
  const { frontier, incremental, stats } = t.maps
  const perMillion = (p: number) => (p * 1e6 < 0.01 ? '&lt;0.01' : (p * 1e6).toFixed(2))
  const rank = 1 + ranking.reduce((n, p, j) => n + Number(p > ranking[i] || (p === ranking[i] && j < i)), 0)
  return `<details><summary>How the 3D fit affected Frontier</summary>
    <div class="test-shifts"><span>Active month score</span><b>${delta(0)}</b><span>Events per active month</span><b>${delta(1)}</b><span>Ranking score</span><b>${delta(2)}</b></div>
    <p>Changes from the 16 fitted geometry terms before global normalization. All other inputs, including earlier maps, stay fixed. The percentages describe model components only.</p>
    </details><details><summary>How Frontier scored this cell</summary>
    <p>The ranking model placed this cell at #${count(rank)}. Adjusting the probabilities preserves the top 5% of cells, although their order can change.</p>
    <div class="test-shifts"><span>Incremental depth</span><b>#${count(incremental.rank[i])}</b><span>Depth stats</span><b>#${count(stats.rank[i])}</b><span>Frontier</span><b>#${count(frontier.rank[i])}</b></div>
    <p>Modeled shares per million worldwide, first for active cell-months and then for M4.8+ events.</p>
    <div class="test-shifts"><span>Active cell-months</span><b>${perMillion(occupancy[i])}</b><span>Including repeats</span><b>${perMillion(intensity[i])}</b><span>After adjusting ranks</span><b>${perMillion(frontier.probability[i])}</b></div>
    <p>Each active month counts once for this cell. The event share includes every M4.8+ earthquake. These shares describe locations only.</p>
    </details>`
}

export function leaderReport(t: Trial) {
  const { groups: g, samples, examples: e, stages, areaChecks, intervals } = t.frontier.diagnosis
  const { all, firstPerMonth } = samples
  const { incrementalOnly: a, depthOnly: b, neither: m } = g
  const link = (key: string, label: string, q: Question = 'leaders') =>
    `<a href="#backtest/${encodeURIComponent(e[key].id)}?compare=${q}">${label}</a>`
  const areas = areaChecks.filter((r) => r.area >= 0.04 && r.area <= 0.06)
  return `<p><a href="#backtest?compare=leaders">Compare the two earlier leaders →</a></p>
    <p><strong>Incremental depth won on hits.</strong> Each map selected ${a.cells} cells the other left out. Those cells held ${a.events} events for Incremental depth and ${b.events} for Depth stats. One cell near ${link('largestIncrementalOnly', 'Amorgós')} accounted for ${e.largestIncrementalOnly.events} of those ${a.events} hits.</p>
    <p>Network activity already caught ${count(stages.networkActivity.hits)}. Network 30 km caught ${count(stages.fixed.hits)}. The extra ${stages.incremental.hits - stages.fixed.hits} hits from measured depth disappear if we count the ${e.largestIncrementalOverFixed.events} events on the ${link('largestIncrementalOverFixed', 'East Pacific Rise')} once.</p>
    <table aria-label="Sensitivity of earlier hit counts to area"><thead><tr><th>Area</th><th>Incremental</th><th>Depth stats</th></tr></thead><tbody>
    ${areas.map((r) => `<tr><td>${Math.round(r.area * 100)}%</td><td>${count(r.incrementalHits)}</td><td>${count(r.depthHits)}</td></tr>`).join('')}</tbody></table>
    <p>Only 5% counts for the replay. The other areas show how sensitive hits are to that choice.</p>
    <p><strong>Depth stats won on log score.</strong> Both maps missed ${count(m.events)} events. Depth stats assigned ${(m.depthMass * 100).toFixed(2)}% of global probability to the cells both left out, versus ${(m.incrementalMass * 100).toFixed(2)}%. Those misses contributed ${signed(m.depthLogTotal, 1)} nats. The remaining events contributed ${signed(all.events * all.depthLogGain - m.depthLogTotal, 1)} nats.</p>
    <p>Counting one event per cell per month changes the gain from ${signed(all.depthLogGain, 5)} to ${signed(firstPerMonth.depthLogGain, 5)} nats/event. For all events, the 95% block interval runs from ${signed(intervals.depthLogGain[0], 5)} to ${signed(intervals.depthLogGain[1], 5)}.</p>
    <p>Both maps caught ${e.largestDepthLogGain.events} events in one ${link('largestDepthLogGain', 'Kamchatka cell')} where Depth stats gained ${e.largestDepthLogGain.depthLogTotal.toFixed(1)} nats. We chose the examples after scoring.</p>
    <p><strong>Where Frontier changed the result.</strong> Against Incremental depth, Frontier gained 31 events in 16 occupied cells and lost 32 in 25 cells. Inspect a gain on the <a href="#backtest/us7000mztq?compare=frontier">Mid-Atlantic Ridge →</a> or a loss <a href="#backtest/us6000q4di?compare=frontier">north of Severnaya Zemlya →</a>.</p>
    <p><a href="./data/leader-diagnosis.json" download>Earlier maps compared ↓</a></p>`
}
