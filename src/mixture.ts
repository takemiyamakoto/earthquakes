// Cell explanations use only the three issued maps and their pre-replay weights.
import { count } from './catalog.ts'
import type { Question, Test, Trial } from './footprint.ts'

interface ValidationComparison {
  hits: number
  gain: number
}
export interface MixtureModel {
  issue: number
  through: number
  order: string[]
  trainingThrough: number
  validationThrough: number
  trainingTargetsAtIssue: number
  trainingEvents: number
  validationEvents: number
  refitEvents: number
  validation: {
    hits: number
    events: number
    againstActivity: ValidationComparison
    againstFixed: ValidationComparison
    againstDepth: ValidationComparison
  }
}
export interface MixtureScores {
  amorgosCell: number
  comparisons: Record<string, Test & { logScore: number; historyLogScore: number }>
}
export interface Amorgos {
  cell: number
  selected: number
  before: { large: number; largeMonths: number; events: number; months: number; eligible: number; deep: number }
  maps: Record<string, { rank: number }>
  replay: { events: number; february: number; exactTen: number }
  terms: { name: string; delta: number }[]
}

const signed = (n: number, digits = 0) =>
  n && Math.abs(n) < 0.5 * 10 ** -digits ? '≈ 0' : (n > 0 ? '+' : '') + n.toFixed(digits)

export function mixtureTraining(t: Trial) {
  const { model: m } = t.mix
  const v = m.validation
  const controls: [string, ValidationComparison][] = [
    ['Mixture 30 km', v.againstFixed],
    ['Activity', v.againstActivity],
    ['Depth stats', v.againstDepth],
  ]
  return `<p>Makoto combines three maps. Activity measures recurrence. Depth stats includes local depth summaries. Density 3D also uses the fitted volume.</p>
    <p>Makoto scores the maps in each cell using past errors, local activity, depth coverage, shape and how much the maps disagree. A softmax converts the scores to weights totaling 100%. We multiply each map’s probability by its weight, add the three and normalize across Earth.</p>
    <p>Each two-year forecast used earlier records only. Makoto learned the weights from ${count(m.trainingEvents)} events in 2004–15. On ${count(m.validationEvents)} validation events in 2016–23, Mixture caught ${count(v.hits)}. Differences below are in hits and nats per event.</p>
    <table aria-label="Mixture minus other maps in validation"><thead><tr><th>2016–23</th><th>Δ hits</th><th>Δ log</th></tr></thead>
    <tbody>${controls.map(([name, s]) => `<tr><td>${name}</td><td>${signed(v.hits - s.hits)}</td><td>${signed(s.gain, 5)}</td></tr>`).join('')}</tbody></table>
    <p><a href="#backtest?compare=mix&weight=on">Map the largest weight →</a> Each color shows which map got the most weight. It doesn’t tell us which map performed best.</p>
    <p>The refit used ${count(m.refitEvents)} events through 2023. We held the maps and weights fixed for 2024–25. The fitted volume describes patterns in reported depths. It cannot establish a physical cause.</p>
    <p><a href="#backtest?compare=mix&amp;cut=tonga">Inspect the 3D fit at Tonga →</a> · <a href="./data/mixture-weights.bin" download>Weights ↓</a></p>`
}

export function mixtureSummary(t: Trial, q: Question) {
  const { amorgos: a } = t.mix
  const s = t.pairs['mix-fixed'].scores
  const uncertain = [s.bootstrap.hitRateInterval, s.bootstrap.interval].some((r) => r && r[0] <= 0 && r[1] >= 0)
  const message = {
    mix: `Mixture vs 30 km · ${signed(s.hits - s.historyHits)} net hits and ${signed(s.gain, 5)} nats/event. ${uncertain ? 'No clear overall gain.' : ''} <a href="#backtest?compare=mix-fixed">Compare 30 km →</a>`,
    'mix-fixed': `The control sets eligible depths to 30 km in both depth maps and relearns the weights. <a href="#backtest/us7000patf?compare=mix-fixed">Inspect ${a.replay.events} events near Amorgós →</a>`,
    'mix-without':
      'The control combines Activity and Depth stats alone. This tests what the fitted volume adds.',
    'mix-geometry':
      'Density 3D uses the fitted volume everywhere. Mixture learns how much weight to give that map in each cell.',
    'mix-activity':
      'Activity uses epicenters, dates and magnitudes. Mixture can also draw on depth summaries and the fitted volume.',
    'mix-stats': 'Depth stats uses local depth summaries and activity. Mixture can also use the fitted 3D map.',
    'mix-level':
      'Density 30 km is a single map. <a href="#backtest?compare=mix-fixed">Compare two mixtures at different depths →</a>',
  }
  return q in message ? `<p class="test-summary">${message[q as keyof typeof message]}</p>` : ''
}

const otherMaps: Record<string, string> = {
  depthOnly: 'Depth stats',
  network: 'Connected 3D',
  networkFixed: 'Connected 30 km',
  networkLocal: 'Local 3D',
  networkActivity: 'Network activity',
  incremental: 'Incremental depth',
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
}

export function mixtureScores(t: Trial) {
  const { comparisons: c } = t.mix.scores
  const linked: [Question, string][] = [
    ['mix', 'History'],
    ['mix-fixed', 'Mixture 30 km'],
    ['mix-without', 'No geometry'],
    ['mix-geometry', 'Density 3D'],
    ['mix-activity', 'Activity'],
    ['mix-stats', 'Depth stats'],
    ['mix-level', 'Density 30 km'],
  ]
  const row = (label: string, s: Test) =>
    `<tr><td>${label}</td><td>${signed(s.hits - s.historyHits)}</td><td>${signed(s.gain, 5)}</td></tr>`
  const keys = Object.keys(c)
  const top = (metric: 'historyHits' | 'historyLogScore') =>
    keys.reduce((a, b) => (c[a][metric] >= c[b][metric] ? a : b))
  const hits = top('historyHits')
  const log = top('historyLogScore')
  return `<p>Mixture minus each comparison in hits and nats per event. Equal weights give each map a third. Global weights use one mix worldwide.</p>
    <table aria-label="Mixture minus other maps in replay"><thead><tr><th>2024–25</th><th>Δ hits</th><th>Δ log</th></tr></thead>
    <tbody>${linked.map(([q, name]) => row(`<a href="#backtest?compare=${q}">${name}</a>`, t.pairs[q].scores)).join('')}
    ${row('Equal weights', c.uniform)}${row('Global weights', c.global)}</tbody></table>
    ${otherMaps[hits] ? `<p>Most hits among all comparisons · ${otherMaps[hits]} with ${count(c[hits].historyHits)}.</p>` : ''}
    ${otherMaps[log] ? `<p>Highest log score among all comparisons · ${otherMaps[log]} with ${c[log].historyLogScore.toFixed(5)} nats/event.</p>` : ''}
    <details><summary>Earlier fits and shuffled depths</summary><table><thead><tr><th>Comparison</th><th>Δ hits</th><th>Δ log</th></tr></thead><tbody>
    ${keys
      .filter((k) => (k !== 'depthOnly' && otherMaps[k]) || k.startsWith('shuffle'))
      .map((k) => row(otherMaps[k] ?? k.replace('shuffle', 'Shuffle '), c[k]))
      .join('')}
    </tbody></table><p>The nine shuffled maps reassign depths within regions and decades in the earlier robustness study. They are diagnostic controls.</p></details>`
}

export function mixtureDetail(t: Trial, i: number) {
  const { weights, amorgos: a } = t.mix
  const maps = [t.maps.density, t.maps.activity, t.maps.stats]
  const labels = ['Density 3D', 'Activity', 'Depth stats']
  const weight = (j: number) => weights[3 * i + j]
  const parts = maps.map((m, j) => weight(j) * m.probability[i])
  const total = parts.reduce((n, p) => n + p, 0)
  const bar = (x: number) => {
    const pct = (x * 100).toFixed(1)
    return `<td style="--portion:${pct}%">${x > 0 && pct === '0.0' ? '&lt;0.1' : pct}%</td>`
  }
  const example =
    i === a.cell
      ? `<p>Near Amorgós, ${count(a.before.large)} M4.8+ events occurred in ${a.before.largeMonths} months during 1973–2023. Density 3D ranked the cell #${count(a.maps.trained.rank)}. Mixture ranked it #${count(t.maps.mixture.rank[i])}. All ${a.replay.events} replay events share that rank. We chose this example after scoring.</p>`
      : ''
  return `<table class="mix-parts" aria-label="Mixture components in this cell"><thead><tr><th>Map</th><th>Weight</th><th>Share</th></tr></thead>
    <tbody>${labels.map((label, j) => `<tr><th scope="row">${label}</th>${bar(weight(j))}${bar(parts[j] / total)}</tr>`).join('')}</tbody></table>
    <details><summary>How much did each map contribute?</summary>
    <p>Weight is how much Makoto used each map. Share is the fraction of this cell’s probability the map supplied after weighting. Neither percentage estimates the chance of an earthquake.</p>
    <p>Without the 3D map, the refitted mixture ranks this cell #${count(t.maps.without.rank[i])}. The cutoff is #${count(t.pairs.mix.scores.selected)}.</p>
    ${example}</details>`
}

export function amorgosReport(t: Trial) {
  const { amorgos: a, weights } = t.mix
  const { cell: i, before: b, replay: r } = a
  const rank = t.maps.mixture.rank[i]
  const thickness = a.terms.find((x) => x.name === 'log thickness')!
  const rows = [
    ['Activity', a.maps.activity.rank],
    ['Depth stats', a.maps.depthOnly.rank],
    ['Density 3D', a.maps.trained.rank],
    ['Density 30 km', a.maps.fixed.rank],
    ['Mixture', rank],
  ]
  return `<p>From 1973 to 2023 the cell recorded ${b.events} M4+ earthquakes across ${b.months} months. Only ${b.large} reached M4.8. Of ${b.eligible} usable depths, ${b.deep} exceeded 70 km.</p>
 <p>Density 3D penalized the thicker fitted volume here. Thickness accounted for ${signed(thickness.delta, 3)} in log probability relative to the 30 km fit. Other terms offset part of the penalty. Depth summaries alone also missed.</p>
 <table><thead><tr><th>Map</th><th>Rank</th><th>Top 5%</th></tr></thead><tbody>
 ${rows.map(([label, n]) => `<tr><td>${label}</td><td>${count(+n)}</td><td>${+n <= a.selected ? 'Inside' : 'Outside'}</td></tr>`).join('')}
 </tbody></table>
 <p>The local share of M4.8+ events was lower than in the surrounding region. That pushed both depth maps’ weights above Activity. Thickness and depth spread also favored the 3D map.</p>
 <p>Makoto gave Activity ${(100 * weights[i * 3 + 1]).toFixed(1)}%, Depth stats ${(100 * weights[i * 3 + 2]).toFixed(1)}% and Density 3D ${(100 * weights[i * 3]).toFixed(1)}%. The cutoff was #${count(a.selected)}.</p>
 <p>${r.february} of the ${r.events} events fell in February 2025. The mixture ranked the cell #${count(rank)} and missed all ${r.events}. Its 30 km control ranked it #${count(t.maps.matched.rank[i])} and caught all ${r.events}. We chose the cell after inspecting earlier replay errors.</p>
 <p><a href="#backtest/us7000patf?compare=mix-fixed">Inspect this cell →</a> · <a download href="./data/amorgos.json">Analysis ↓</a> · <a download href="./data/mixture-evidence.json">Weights by feature ↓</a></p>`
}
