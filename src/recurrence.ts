import type { Test, Trial, Question } from './footprint.ts'
import { count } from './catalog.ts'

interface Validation {
  issue: number
  events: number
  hits: number
  gain: number
}
interface Selection {
  index: number
  trials: { by_pair: Validation[][] }[]
}
export interface DensityModel {
  order: string[]
  trainingTargetsAtIssue: number
  issue: number
  validationThrough: number
  refitEvents: number
  validation: { history: Validation[]; activity: Selection; shape: Selection; withoutSurface: Validation[] }
}
export interface DensityScores {
  againstHistory: Test
  againstConstantDepth: Test
  againstActivity: Test
  againstDepthOnly: Test
  activityAgainstHistory: Test
}

const signed = (x: number, n = 0) => (x > 0 ? '+' : '') + x.toFixed(n)

export function densityTraining(t: Trial) {
  const { validation: v, refitEvents } = t.density
  const [fit, fixed] = v.shape.trials[v.shape.index].by_pair
  const [activity] = v.activity.trials[v.activity.index].by_pair
  return `<p>Makoto first learns how much to count repeated shocks. It compares raw counts with the number of active months and spreads sparse observations over a wider area.</p>
    <p>Next it learns where the 3D fit corrects the remaining errors. Inputs include depth, dip, curvature and how regularly the cell was active.</p>
    <p>Validation hits · each forecast covers two years</p>
    <table><thead><tr><th>Start</th><th>Activity</th><th>30 km</th><th>3D</th></tr></thead><tbody>
    ${fit.map((s, i) => `<tr><td>${s.issue}</td><td>${count(activity[i].hits)}</td><td>${count(fixed[i].hits)}</td><td>${count(s.hits)}</td></tr>`).join('')}
    </tbody></table>
    <p>The control sets all eligible depths to 30 km. The 3D model gained 96 validation hits over that control, including 66 in 2018–19.</p>
    <p>Training used 2002–15. The 3D and 30 km models shared a training schedule chosen on 2016–23. We refitted on ${count(refitEvents)} events through 2023. Both maps stayed fixed for the replay.</p>
    <p><a href="#backtest?compare=density&amp;cut=tonga">Explore the 3D fit at Tonga →</a></p>
    <p><a href="./data/density-effects.bin" download>Cell contributions ↓</a> · <a href="#backtest?compare=density-fixed&amp;case=kamchatka">Kamchatka replay →</a></p>
    <p>The fitted shapes describe concentrations of recorded earthquakes. They cannot establish causes, timing or hazard.</p>`
}

export function densitySummary(t: Trial, q: Question) {
  const s = t.pairs['density-fixed'].scores
  const message =
    q === 'density'
      ? `Fixed depth caught ${s.historyHits - s.hits} more events. The log gain was uncertain. <a href="#backtest?compare=density-fixed">Compare 30 km →</a>`
      : q === 'density-fixed'
        ? '<a href="#backtest/us7000patf?compare=density-fixed">One cell near Amorgós →</a> held 27 of the 56 events only fixed depth caught. We identified it after scoring.'
        : q === 'density-activity'
          ? 'Activity uses locations, dates and magnitudes. Density 3D also uses reported depths and the fitted volume.'
          : q === 'density-depth'
            ? 'The depth summaries alone caught one more event and scored slightly better. Both differences are uncertain.'
            : 'Both maps use only epicenters, dates and magnitudes. Activity learns how much to count repeated events.'
  return `<p class="test-summary">${message}</p>`
}

export function densityScores(t: Trial) {
  const maps = ['density', 'density-fixed', 'density-activity', 'density-depth'] as const
  return `<p>Density 3D minus each comparison, in hits and nats per event.</p>
    <table><thead><tr><th>Comparison</th><th>Hits</th><th>Log gain</th></tr></thead>
    <tbody>${maps
      .map((key, i) => {
        const s = t.pairs[key].scores
        return `<tr><td><a href="#backtest?compare=${key}">${['History', '30 km', 'Activity', 'Depth stats'][i]}</a></td><td>${signed(s.hits - s.historyHits)}</td><td>${signed(s.gain, 5)}</td></tr>`
      })
      .join('')}</tbody></table>`
}

export function densityDetail(t: Trial, i: number) {
  const sources = ['history', 'activity', 'stats', 'constant', 'density'] as const
  const limit = t.pairs.density.scores.selected
  const terms = Array.from(t.effects.subarray(i * 5, i * 5 + 5))
  const scale = Math.max(...terms.map(Math.abs), 0.001)
  const labels = ['3D projection', 'Shape', 'Past activity', 'Local depths', 'Normalization']
  return `<details><summary>Why 3D differs from 30 km</summary>
    <p>Both fits start from the same activity map. These terms add up to the log probability difference of ${signed(
      terms.reduce((s, v) => s + v, 0),
      3,
    )} for this cell.</p>
    ${terms.map((v, j) => `<div class="test-effect"><span>${labels[j]}</span><i style="width:${(Math.abs(v) * 49) / scale}%;${v >= 0 ? 'left' : 'right'}:50%"></i><span>${signed(v, 3)}</span></div>`).join('')}
    <p>Bars to the right raise the 3D probability. Shape includes dip and curvature. Past activity refers to events grouped on each fitted component. Normalization includes clipping. These terms describe the model’s calculation.</p>
    </details><details><summary>How this cell ranked across models</summary>
    <div class="density-ranks">${sources
      .map((key, j) => {
        const m = t.maps[key]
        const rank = m.rank[i]
        const label = ['History', 'Activity', 'Depth stats', '30 km', 'Density 3D'][j]
        return `<span>${label}</span><b class="${rank <= limit ? 'hit' : 'miss'}">#${count(rank)}</b><span>${(m.probability[i] / t.maps.history.probability[i]).toFixed(2)}×</span>`
      })
      .join('')}</div>
    <p>Each multiple compares this cell’s probability with history. A smaller rank puts the cell closer to first place. The cutoff is #${count(limit)}.</p></details>`
}
