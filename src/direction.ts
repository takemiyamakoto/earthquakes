import { count } from './catalog.ts'
import type { Test } from './footprint.ts'

interface CellCase {
  cell: number
  id: string
  priorRank: number
  shiftedRank: number
  logShift: number
  priorLogMargin: number
  shiftedLogMargin: number
  full: number
  directOnly: number
  combined: number
  depths: number
  events: number
  transportNats: number
}
interface Selection {
  cells: number
  hits: number
}
interface Change {
  events: number
  hits: number
  gain: number
  nats: number
}
export interface DirectionDiagnosis {
  cells: number
  events: number
  selected: number
  transportScore: Test
  sources: Record<string, string>
  earlier: { rank: { transport: { sameSign: number }; direct: { sameSign: number } } }
  boundary: {
    priorCutoff: number
    correctedCutoff: number
    combined: Selection
    shiftOnly: Selection
    residual: Selection
  }
  cases: CellCase[]
  transportLoss: { largest: CellCase }
  comparisons: Record<string, { all: Change; first: Change; repeats: Change }>
}

const pct = (log: number) => (log > 0 ? '+' : '') + (100 * Math.expm1(log)).toFixed(2) + '%'
const link = (c: CellCase, label: string, q: 'residual' | 'transport') =>
  `<a href="#backtest/${encodeURIComponent(c.id)}?compare=${q}">${label}</a>`

export function directionReport(d: DirectionDiagnosis) {
  const { combined, shiftOnly, residual } = d.boundary
  const movement = 100 * (1 - d.boundary.correctedCutoff / d.boundary.priorCutoff)
  const { transportWithDirect: t, connectedVsLocal: n } = d.comparisons
  const macquarie = d.cases.find((c) => c.full > d.selected && c.directOnly <= d.selected)!
  const unchanged = d.cases.find((c) => c.logShift === 0 && c.combined > d.selected && c.full <= d.selected)!
  const loss = d.transportLoss.largest
  const row = (label: string, s: Change) =>
    `<tr><td>${label}</td><td>${count(s.events)}</td><td>${s.nats.toFixed(2)}</td></tr>`
  const { rank } = d.earlier
  const changed = (inside: boolean) =>
    d.cases.reduce((sum, c) => {
      const moved = (c.full <= d.selected) === inside && (c.combined <= d.selected) !== inside
      return sum + (moved ? c.events : 0)
    }, 0)
  return `<p>Residual 3D gained ${changed(true)} hits and lost ${changed(false)} against <a href="#backtest?compare=residual">Combined</a>. Two losses were near Basotu, Tanzania.</p>
    <p>At the old cutoff, the new ranking would have selected ${count(shiftOnly.cells)} cells and lost ${combined.hits - shiftOnly.hits} hits. To keep ${count(residual.cells)} cells, the cutoff fell ${movement.toFixed(2)}%. That added ${residual.hits - shiftOnly.hits} hits. One was near the ${link(unchanged, 'Balleny Islands', 'residual')}, where the local score stayed unchanged.</p>
    <p>To isolate direction, we switched off the terms that compare spreading activity along curved sheets with spreading it equally in every direction. The earlier 3D features stayed on. Between 2004–15 and 2016–23, only ${rank.transport.sameSign} of 16 directional ranking weights kept the same sign, versus ${rank.direct.sameSign} for Direct 3D.</p>
    <p>Enabling direction cost one hit near ${link(macquarie, 'Macquarie Island', 'transport')}. Its raw rank was one place outside the cutoff, before adjusting probabilities. The cell had no eligible historical depths. Combined also missed it. Most of the log loss came from repeats. Both 95% block intervals include zero.</p>
    <table aria-label="Effect of enabling directional terms in 2024–25"><thead><tr><th>2024–25</th><th>Events</th><th>Total nats</th></tr></thead>
    <tbody>${row('First per cell-month', t.first)}${row('Repeats', t.repeats)}${row('All', t.all)}</tbody></table>
    <p>One ${link(loss, 'Kamchatka cell', 'transport')} had ${loss.depths} eligible depths. A ${(-100 * Math.expm1(loss.transportNats / loss.events)).toFixed(2)}% probability drop across ${loss.events} events cost ${(-loss.transportNats).toFixed(2)} nats.</p>
    <p>In the earlier Network study, connecting nearby sheets also cost ${(-n.all.nats).toFixed(2)} nats versus local sheets alone. These comparisons are exploratory. We chose examples after scoring.</p>
    <p><a href="./data/direction-diagnosis.json" download>Direction analysis ↓</a></p>`
}

export function directionDetail(d: DirectionDiagnosis, i: number) {
  const largest = d.transportLoss.largest
  const c = i === largest.cell ? largest : d.cases.find((r) => r.cell === i)
  if (!c) return ''
  const direction = pct(c.transportNats / c.events)
  return `<details><summary>How close was the cutoff?</summary>
    <p>Before the final probability adjustment, this cell moved from rank #${count(c.priorRank)} to #${count(c.shiftedRank)}. The top ${count(d.selected)} qualify.</p>
    <div class="test-shifts"><span>Above or below old cutoff</span><b>${pct(c.priorLogMargin)}</b><span>Local score change</span><b>${pct(c.logShift)}</b><span>Above or below new cutoff</span><b>${pct(c.shiftedLogMargin)}</b></div>
    <p>The cell held ${count(c.depths)} eligible M4+ depth ${c.depths === 1 ? 'record' : 'records'} in 1973–2023. Nearby observations also inform the fitted sheets.</p>
    <p>Switching on directional terms changed final probability by ${direction}. ${link(c, 'Compare on the globe →', 'transport')}</p></details>`
}
