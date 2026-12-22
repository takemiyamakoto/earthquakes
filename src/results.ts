import { count, type Model } from './catalog.ts'
import { $ } from './globe.ts'

interface Result {
  gain: number
  interval: [number, number]
  monthly: number[]
  yearly: number[]
  occupied_gain: number
}
interface Scores {
  baseline: number
  curvature: Result
  crossing: Result
  both: Result
}
export interface Contribution {
  group: number
  n: number
  last_six: number
  spatial: number
  temporal: number
}
interface Run {
  groups: Contribution[]
  spatial: Scores
  temporal: Scores
  near_cells: number
  near_events: number
  baseline_near_events: number
}
export interface Study extends Run {
  cells: number
  cell_km: number
  events: number
  monthly: { events: number; cells: number }[]
  sensitivity: Run
}
const signed = (n: number) => (n > 0 ? '+' : '') + n.toFixed(4)
const tone = (v: number) => (v > 0 ? 'positive' : 'negative')
const variants = ['curvature', 'crossing', 'both'] as const
const labels = ['Curvature', 'Intersection proximity', 'Both']
type Topic = 'spatial' | 'temporal' | 'depth'

function depthResults(model: Model) {
  const check = model.levels[2].sensitivity
  return `<h1 id="title">How deep was the earthquake?</h1>
  <p>Given an epicenter, the model estimates depth from one quadratic fitted to the whole group. Selecting whichever of two sheets came closest to the observed depth would reveal the answer.</p>
  <table><caption>Mean absolute depth error in km · lower is better</caption>
  <thead><tr><th>Scale</th><th>Median</th><th>Plane</th><th>Curve</th></tr></thead>
  <tbody>${model.levels.map(({ test }, i) => `<tr><td>${['Broad', 'Regional', 'Local'][i]}</td><td>${test.median.toFixed(2)}</td><td>${test.plane.toFixed(2)}</td><td>${test.curve.toFixed(2)}</td></tr>`).join('')}</tbody></table>
  <p>For this comparison, all three fits use ${count(model.train)} events through 2023. The test covers ${count(model.test)} events in 2024–25. A single global median gives ${model.global_mae.toFixed(2)} km of error. Some groups improve while others do worse.</p>
  <p>Excluding exact 10 km depths, the refitted local curve scores ${check.curve_refit.toFixed(2)} km against ${check.refit.toFixed(2)} km for the refitted plane on the same ${count(check.n)} test events. We kept the groups fixed and required 40 remaining training events.</p>
  <button class="action" id="see-depth">See the Tonga section →</button>`
}

function byPeriod(result: Result, study: Study) {
  const months = ['Jan–Feb', 'Mar–Apr', 'May–Jun', 'Jul–Aug', 'Sep–Oct', 'Nov–Dec']
  const blocks = Array.from({ length: 12 }, (_, i) => {
    const a = study.monthly[i * 2].events,
      b = study.monthly[i * 2 + 1].events
    return {
      label: months[i % 6] + ' ' + (i < 6 ? '2024' : '2025'),
      n: a + b,
      gain: (result.monthly[i * 2] * a + result.monthly[i * 2 + 1] * b) / (a + b),
    }
  })
  const range = Math.max(...blocks.map((row) => Math.abs(row.gain)), 0.00001)
  const strongest = blocks.reduce(
    (prev, b, i) => (Math.abs(b.gain) > Math.abs(blocks[prev].gain) ? i : prev),
    0,
  )
  const describe = (i: number) =>
    blocks[i].label + ' · ' + count(blocks[i].n) + ' events · ' + signed(blocks[i].gain)
  const html = `<div class="chart-head"><strong>Both features by period</strong><output id="pair-value">${describe(strongest)}</output></div>
    <div class="pairs">${blocks.map(({ gain }, i) => `<button aria-label="${describe(i)}" class="${tone(gain)}" style="--h:${(Math.abs(gain) * 48) / range}%"></button>`).join('')}</div>
    <div class="axis"><span>2024 · ${signed(result.yearly[0])}</span><span>2025 · ${signed(result.yearly[1])}</span></div>`
  return { html, describe }
}

export function results(
  study: Study,
  model: Model,
  showMap: (omitTen: boolean, kamchatka?: boolean) => void,
  openTonga: () => void,
) {
  const modal = document.querySelector('dialog')!
  modal.classList.add('report')
  modal.onclose = () => {
    modal.classList.remove('report')
    modal.onclose = null
  }
  $('contents').innerHTML = `<h2>Exploratory results · 2024–25</h2>
    <div class="segmented" id="topics"><button>Where</button><button>When</button><button>Depth</button></div>
    <section id="study-content"></section>`
  const topics: Topic[] = ['spatial', 'temporal', 'depth']
  const buttons = document.querySelectorAll<HTMLButtonElement>('#topics button')
  let omit = false
  function render(topic: Topic) {
    buttons.forEach((b, i) => b.setAttribute('aria-pressed', String(topics[i] === topic)))
    const out = $('study-content')
    if (topic === 'depth') {
      out.innerHTML = depthResults(model)
      $('see-depth').onclick = () => {
        modal.close()
        openTonga()
      }
      return
    }
    const spatial = topic === 'spatial'
    const run = omit ? study.sensitivity : study
    const scores = run[topic]
    const all = scores.both
    const driver = run.groups.reduce((a, b) => (a.spatial > b.spatial ? a : b))
    const rest = (all.gain * study.events - driver.spatial) / (study.events - driver.n)
    const highlight = spatial && !omit && driver.group === 49
    const range = Math.max(0.00001, ...variants.flatMap((v) => scores[v].interval.map(Math.abs)))
    const pos = (v: number) => 50 + (47 * v) / range + '%'
    const chart = byPeriod(all, study)
    const verdict =
      all.interval[0] <= 0 && all.interval[1] >= 0
        ? 'The interval includes zero.'
        : all.interval[1] < 0
          ? 'The interval falls below zero.'
          : 'The interval lies above zero.'
    out.innerHTML = `<h1 id="title">${spatial ? 'Where did earthquakes occur?' : 'Which month did an event fall in?'}</h1>
      <p>${spatial ? `We compare ${count(study.cells)} equal-area cells, roughly ${Math.round(study.cell_km)} km across. The baseline uses 2015–20 activity in and around each cell and whether a fitted sheet covers its center.` : 'Within each cell, we compare the first month of a two-month period with the second. Does geometry change how recent activity relates to that split? The baseline already includes month length and local and nearby activity.'}</p>
      <div id="cohorts" class="segmented"><button aria-pressed="${!omit}">All training depths</button><button aria-pressed="${omit}">Omit exact 10 km</button></div>
      <div class="chart-head"><strong>Gain over baseline</strong><small>Log score · nats per event</small></div>
      <div class="forest">${variants
        .map((v, i) => {
          const {
            gain,
            interval: [lo, hi],
          } = scores[v]
          return `<div><span>${labels[i]}</span><div class="whisker" role="img" aria-label="95% interval ${signed(lo)} to ${signed(hi)}">
          <i style="left:${pos(lo)};right:calc(100% - ${pos(hi)})"></i><b class="${tone(gain)}" style="left:${pos(gain)}"></b></div><strong class="${tone(gain)}">${signed(gain)}</strong></div>`
        })
        .join('')}</div>
      <p class="small">Positive scores favor the added features. Lines show 95% ranges from resampling 12 periods. Both features together scored ${signed(all.gain)} [${signed(all.interval[0])}, ${signed(all.interval[1])}]. ${verdict}</p>
      ${chart.html}
      <p class="small">${spatial ? `${count(run.near_events)} of ${count(study.events)} events occurred in cells centered within 100 km of a crossing. The baseline assigned ${count(Math.round(run.baseline_near_events))} events to those cells.` : 'The test holds the total number of events in each cell and period fixed. It cannot tell whether an earthquake will occur.'} Counting each occupied cell once per month changes the combined gain to ${signed(all.occupied_gain)}.</p>
      ${highlight ? `<p class="driver"><strong>Kamchatka drove the gain.</strong> ${count(driver.last_six)} of ${count(driver.n)} test events in this group fell in July–December 2025. Setting this group aside after inspecting the results gives ${signed(rest)} for the other ${count(study.events - driver.n)} events.</p>` : ''}
      <div class="report-actions"><button class="action" id="see-study">View study geometry →</button>
      ${highlight ? '<button class="text-action" id="driver">Inspect Kamchatka →</button>' : ''}</div>
      <details><summary>Design and limitations</summary>
        <p>Geometry uses 2015–20 earthquakes. The switch omits exact 10 km depths from geometry only. For each fit we calibrated the activity models on 2021–23, then scored all ${count(study.events)} events in 2024–25. We had already inspected these years during earlier exploration.</p>
        <p>Curvature measures the sharpest bend in a supported sheet at each cell center. Intersection proximity decays exponentially with horizontal distance over 100 km. The timing model interacts each feature with the preceding month's counts, frozen before the pair starts.</p>
        <p>Only 12 periods are available. The ranges omit fitting uncertainty and may be affected by aftershocks. These results do not establish causes or predict earthquake dates. <a href="https://github.com/takemiyamakoto/earthquakes/blob/master/docs/occurrence.md" target="_blank" rel="noopener">Full methods ↗</a></p>
      </details>`
    document.querySelectorAll<HTMLButtonElement>('#cohorts button').forEach(
      (b, i) =>
        (b.onclick = () => {
          omit = Boolean(i)
          render(topic)
          document
            .querySelectorAll<HTMLButtonElement>('#cohorts button')
            [i].focus({ preventScroll: true })
        }),
    )
    document.querySelectorAll<HTMLButtonElement>('.pairs button').forEach(
      (b, i) =>
        (b.onfocus =
          b.onpointerenter =
          b.onclick =
            () => {
              $('pair-value').textContent = chart.describe(i)
            }),
    )
    if (highlight)
      $('driver').onclick = () => {
        modal.close()
        showMap(false, true)
      }
    $('see-study').onclick = () => {
      modal.close()
      showMap(omit)
    }
  }
  buttons.forEach((b, i) => (b.onclick = () => render(topics[i])))
  render('spatial')
  modal.showModal()
  modal.scrollTop = 0
}
