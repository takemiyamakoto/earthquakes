import { count, xyz, type Quake } from './catalog.ts'
import { backtestLayer, drawOutcomes, type BacktestLayer } from './backtest-layer.ts'
import type { Overlay } from './overlays.ts'
import type { Trial } from './footprint.ts'
import { day } from './feed.ts'
import { observeArchive, type ArchiveState } from './learning-data.ts'
import { firstIssue, type Arm } from './learning.ts'
import { movement, updatedFit, week } from './deform.ts'
import type { ResponseModel } from './response.ts'
import type { Fit } from './subsurface.ts'
import type { Answer, Ask, Control, Snapshot, Variant } from './learning.worker.ts'
import { cleanResults } from './clean-results.ts'
import { supportResults } from './support-results.ts'
import { gateResults } from './gate-results.ts'
import { warpResults } from './warp-results.ts'
import { novelResults } from './novel-results.ts'
import './learning.css'

const el = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T
const iso = (time: number) => new Date(time).toISOString().slice(0, 10)
const date = (time: number) =>
  new Date(time).toLocaleDateString('en-GB', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    timeZone: 'UTC',
  })
const pct = (x: number) => (100 * x).toFixed(1) + '%'
const signed = (x: number) => (x > 0 ? '+' : '') + x.toFixed(4)
const original = {
  learning: 'Daily learning',
  constant: 'Fixed weights',
  radial: 'Radial spread',
  muted: 'No added 3D',
}
const shapeLabels = { flex: 'Evolving 3D', local: 'Patch rates only' }
const controls = {
  plain: 'Shape held fixed',
  frozen: 'Step disabled',
  isotropic: 'Activity only',
}
const responseLabels = { response: 'Learned response', ...controls }
const novelLabels = { novel: 'Adaptive field', still: 'Field held fixed' }
const lastReplay = Date.UTC(2025, 11, 31)
const labels = {
  learning: original.learning,
  ...novelLabels,
  ...responseLabels,
  ...shapeLabels,
  constant: original.constant,
  radial: original.radial,
  muted: original.muted,
}
type Totals = Record<Arm | 'stable' | 'combined', { hits: number; log: number }> & { events: number }
type Study = { all: Totals; first: Totals; comparisons: { constant: { log: number[] } } }
function results(data: { replay: Study; extension: Study }) {
  function comparison(s: Study, name: string) {
    const a = s.all
    const rows = Object.entries({ ...original, stable: 'Stable 3D', combined: 'Combined' }).map(
      ([key, label]) => {
        const r = a[key as keyof typeof original]
        return `<tr><td>${label}</td><td>${count(r.hits)}</td><td>${r.log.toFixed(4)}</td></tr>`
      },
    )
    return `<table class="daily-board"><thead><tr><th>${name}</th><th>Hits</th><th>Mean log</th></tr></thead><tbody>${rows.join('')}</tbody></table>
      <p>${count(a.events)} events. Compared with fixed weights, daily learning changed mean log probability by ${signed(a.learning.log - a.constant.log)} nats/event. The 95% range from resampling months is ${s.comparisons.constant.log.map(signed).join(' to ')}.</p>`
  }
  const first = data.replay.first
  return (
    comparison(data.replay, '2024–25') +
    `
  <p>With only the first event in each cell per month, that change was ${signed(first.learning.log - first.constant.log)}. The overall gain depends on repeats.</p>
  <p>Compared with radial spreading, using 3D profiles changed hits by ${data.replay.all.learning.hits - data.replay.all.radial.hits} and log score by ${signed(data.replay.all.learning.log - data.replay.all.radial.log)} nats/event.</p>
  <p>The first four models see the same earlier events. Stable 3D and Combined stayed fixed for two years, so they had less information. Higher log scores are better.</p>
  ${comparison(data.extension, '2026¹')}
  <p>¹ Through 21 December. Both periods are exploratory replays using revised origin times. The archive cannot establish when reports first became available.</p>
  <a href="./data/learning-score.json" download>Download results ↓</a>`
  )
}
type Score = Record<'flex' | 'local' | 'learning' | 'constant', { hits: number; log: number }> & {
  events: number
}
interface ShapeStudy {
  all: Score
  first: Score
  comparisons: { local: { log: number[] } }
  examples: { local: Record<'logGain' | 'logLoss', { issue: string; lat: number; lon: number }> }
}
const delta = (s: Score) => (s.flex.log - s.local.log).toFixed(6)
function shapeResults(data: { replay: ShapeStudy; extension: ShapeStudy }) {
  function board(name: string, s: ShapeStudy) {
    const rows = (['flex', 'local', 'learning', 'constant'] as const).map(
      (k) =>
        `<tr><td>${labels[k]}</td><td>${count(s.all[k].hits)}</td><td>${s.all[k].log.toFixed(6)}</td></tr>`,
    )
    return `<table class="daily-board"><thead><tr><th>${name}</th><th>Hits</th><th>Mean log</th></tr></thead><tbody>${rows.join('')}</tbody></table>
      <p>${count(s.all.events)} events. Changing shape added ${delta(s.all)} nats/event over patch rates alone. The 95% range from resampling months was ${s.comparisons.local.log.map((x) => x.toFixed(6)).join(' to ')}.</p>`
  }
  return `<p>Both weekly models learn the same patch rates. Only Evolving 3D can change the shape of a patch. Higher mean log scores are better.</p>
    ${board('2024–25', data.replay)}
    <p>No hit changed between those two models. Counting only the first event in each cell per month, the log gain was ${delta(data.replay.first)}.</p>
    <p>Inspect the largest total changes in log score for one cell on one day.</p>
    <button id="shape-gain">Largest gain · ${data.replay.examples.local.logGain.issue}</button>
    <button id="shape-loss">Largest loss · ${data.replay.examples.local.logLoss.issue}</button>
    ${board('2026¹', data.extension)}
    <p>¹ Through 21 December. Both replays are exploratory. Of three extra hits, one received more probability. The other two crossed the cutoff because scores elsewhere changed.</p>
    <button id="shape-hit">Local gain · 3 Oct 2026 →</button>
    <button id="shape-cut">Cutoff change · 28 Jun 2026 →</button>
    <a href="./data/deform-score.json" download>Download shape results ↓</a>`
}
const responseRows = {
  ...responseLabels,
  combinedDaily: 'Combined daily',
  ...shapeLabels,
  ...original,
}
type ResponseScores = Record<keyof typeof responseRows, { hits: number; log: number }> & { events: number }
type Example = { issue: string; lat: number; lon: number }
type ResponseStudy = {
  replay: {
    all: ResponseScores
    first: ResponseScores
    withoutTen: ResponseScores
    comparisons: Record<'plain' | 'constant' | 'frozen', { gained: number; lost: number; log: number[] }>
    examples: Record<Control, Record<'gained' | 'lost' | 'logGain' | 'logLoss', Example | null>>
  }
}
function responseResults({ replay }: ResponseStudy) {
  const { all, first, comparisons, withoutTen } = replay
  const rows = (Object.keys(responseRows) as (keyof typeof responseRows)[]).map(
    (k) =>
      `<tr><td>${responseRows[k]}</td><td>${count(all[k].hits)}</td><td>${all[k].log.toFixed(6)}</td></tr>`,
  )
  const contrast = (k: 'plain' | 'constant') => {
    const c = comparisons[k]
    return `<p>Against ${labels[k]}, the response gained ${c.gained} hits and lost ${c.lost}. Mean log changed by ${(all.response.log - all[k].log).toFixed(6)} nats/event. The 95% range from resampling months was ${c.log.map((x) => x.toFixed(6)).join(' to ')}.</p>`
  }
  return `<p>Exploratory replay of ${count(all.events)} M4.8+ events. Daily maps use earlier days only. A hit falls in the top 5% of Earth. Higher log scores are better.</p>
    <table class="daily-board"><thead><tr><th>2024–25</th><th>Hits</th><th>Mean log</th></tr></thead><tbody>${rows.join('')}</tbody></table>
    <p>Learned response led the earlier trial on log score. Turning off the shape step after training tied its hits. Shape alone added ${(all.response.log - all.frozen.log).toFixed(6)} nats/event. The 95% range from resampling months was ${comparisons.frozen.log.map((x) => x.toFixed(6)).join(' to ')}.</p>
    ${contrast('constant')}
    <p>Shape held fixed was retrained with the same 3D inputs. Activity only was retrained without the new 3D inputs. Both retain the Combined background, which includes depth statistics.</p>
    ${contrast('plain')}
    <p>All four gains were in one cell on the southern East Pacific Rise on 14 June 2025. Its rank rose from 3,675 to 3,661 because the cutoff fell elsewhere. Disabling the shape step kept all four.</p>
    <p>Counting only the first event per cell each month (${count(first.events)} events), the response caught ${first.response.hits - first.constant.hits} more than fixed weights but lost ${(first.constant.log - first.response.log).toFixed(4)} nats/event. Repeats account for the overall log gain.</p>
    <p>Omitting events reported at exactly 10 km left ${count(withoutTen.events)} events. Response and the retrained fixed shape both caught ${count(withoutTen.response.hits)}.</p>
    <p>Inspect a changed hit or isolate the largest changes in log probability from the shape step alone.</p>
    <div id="response-examples"></div>
    <a href="./data/response-score.json" download>Scores ↓</a> · <a href="./data/response-gains.json" download>Changed hits ↓</a> · <a href="./data/response-model.json" download>Model ↓</a>`
}
export interface DailyPanel {
  geometryNote(): string
  stop(): void
  hash(): string
  layer(): BacktestLayer
  marks: Overlay
}

export function dailyPanel(
  trial: Trial,
  catalog: Quake[],
  yearUrl: string,
  params: URLSearchParams,
  sync: () => void,
  focus: (lat: number, lon: number, depth?: boolean) => void,
  activate: (fit: Fit) => void,
): DailyPanel {
  const body = el('daily-body'),
    timeBar = el('daily-time'),
    tab = el<HTMLAnchorElement>('daily-tab')
  const cells = trial.maps.stable.layer.cells
  document.body.classList.add('daily', 'unscored')
  tab.href = '#backtest'
  tab.textContent = 'Fixed replay →'
  el('test-caption').textContent = 'Daily learning'
  el('test-panel').scrollTop = 0
  body.hidden = timeBar.hidden = false
  body.innerHTML = `<select aria-label="Daily forecast" id="daily-arm">${Object.entries(labels)
    .map(([k, v]) => `<option value="${k}">${v}</option>`)
    .join('')}</select>
  <label id="novel-variant" hidden>Training
    <select id="novel-mode">
      <option value="separate">Two stages</option><option value="joint">Joint</option>
      <option value="clean">First · no 10 km</option><option value="calibrated">First · calibrated</option>
      <option value="support">First · local support</option>
      <option value="gate">First · gated 3D</option>
      <option value="warp">First · learned motion</option>
      <option value="lean">First · 10 directions</option>
      <option value="six">First · 6 directions</option>
    </select>
  </label>
  <div id="daily-status" role="status">Replaying earlier forecasts…</div>
  <div id="daily-info" hidden>
    <h3 id="daily-issue"></h3><p id="daily-observed"></p>
    <button id="warp-summary" hidden aria-controls="warp-study">2024–25 first-event scores →</button>
    <button id="gate-summary" hidden aria-controls="gate-study">2024–25 gated 3D scores →</button>
    <button id="support-summary" hidden aria-controls="support-study">2024–25 scores and Azerbaijan →</button>
    <label class="toggle" id="novel-filter" hidden>First events only<input type="checkbox" id="novel-first" role="switch" aria-describedby="novel-help"></label>
    <label class="toggle" id="novel-rerank" hidden>Rerank eligible cells<input type="checkbox" id="novel-eligible" role="switch" aria-describedby="novel-help"></label>
    <label id="clean-against" hidden>Compare with<select id="clean-control">
      <option value="off">Movement off</option><option value="refit">Refit · fixed 3D</option>
      <option value="earlier" hidden>Earlier fixed refit</option>
    </select></label>
    <p id="novel-help" hidden>Keep the first M4.8+ epicenter per cell each UTC month. The forecast stays the same.</p>
    <div id="daily-inputs"></div>
    <p id="daily-context"></p>
    <div id="daily-update"></div>
    <button id="try-warp" hidden>First events · learned motion →</button>
    <button id="try-gate" hidden>First events · gated 3D →</button>
    <button id="try-clean" hidden>First events · local support →</button>
    <button id="try-novel" hidden>Explore adaptive field →</button>
    <button id="try-response" hidden>Explore learned response →</button>
    <button id="try-shape" hidden>See how the 3D fit evolves →</button>
    <div id="daily-shape" hidden>
      <div id="shape-flips"></div>
      <p id="shape-change"></p>
      <button id="shape-focus"></button>
      <button id="response-global" hidden>Show strongest worldwide →</button>
      <label id="response-pair" hidden>Compare with
        <select id="response-control">${Object.entries(controls)
          .map(([k, v]) => `<option value="${k}">${v}</option>`)
          .join('')}</select>
      </label>
      <button id="shape-toggle"></button>
    </div>
    <p id="daily-feed"></p>
    <button id="daily-retry">Check USGS again</button>
    <div id="daily-list"></div>
    <details id="warp-study"><summary>First events · learned motion</summary><div>Loading replay…</div></details>
    <details id="gate-study"><summary>First events · gated 3D</summary><div>Loading replay…</div></details>
    <details id="support-study"><summary>First events · local support</summary><div>Loading replay…</div></details>
    <details id="clean-study"><summary>First events without 10 km</summary><div>Loading replay…</div></details>
    <details id="novel-study"><summary>Did 3D help without repeats?</summary><div>Loading results…</div></details>
    <details id="response-study"><summary>How did learned response score?</summary><div id="response-results">Loading replay…</div></details>
    <details id="deformation-study"><summary>Why did deformation tie on hits?</summary>
      <p>In 2024–25 Learned response caught the same 5,852 events with the shape step on or off. Enabling it made 342 swaps across 319 daily maps. No M4.8+ event fell in a cell that entered or left the top 5% that day.</p>
      <p>The step redistributes recent activity. None of the 19 misses within 100 places below the cutoff had a recent source close enough to change its probability.</p>
      <p>Deformation cost 0.000192 nats per first event in each cell each month. It gained 0.000580 per repeat.</p>
      <p>Compare ranks with the shape step off → on.</p>
      <div id="deformation-examples">Loading ranks…</div>
      <a href="./data/deformation-audit.json" download>Download the audit ↓</a>
    </details>
    <details id="loss-study"><summary>Why did Evolving 3D lose two hits?</summary>
      <p>Evolving 3D lost four hits against fixed weights and gained two in one cell near Edd, Eritrea, just 33 minutes apart.</p>
      <p>Daily weights cost one net hit and patch rates cost another. Moving the shapes changed no hits. On all four losses, the 30-day memory raised scores elsewhere, pushing up the cutoff for the top 3,667 cells.</p>
      <p>Open a day on the globe. Ranks run from fixed weights to Evolving 3D to learned response. The new rule missed all six. Its gains came elsewhere.</p>
      <div id="loss-examples">Loading ranks…</div>
      <a href="./data/fixed-losses.json" download>Download the breakdown ↓</a>
    </details>
    <details><summary>Does changing shape help?</summary><div id="shape-results">Loading replay…</div></details>
    <details><summary>Does learning help?</summary><div id="daily-results">Loading replay…</div></details>
    <details><summary>How it learns</summary>
      <p>At each UTC midnight, the model estimates where an M4.8+ epicenter would fall that day. Orange covers the highest ranked 5% of Earth. Green circles and pink diamonds show hits and misses for that day. White rings mark changes in hit status. Rank arrows and log changes compare the active pair, from the comparison map to the model that can change shape.</p>
      <p>All first-event models keep the first M4.8+ report per cell each UTC month, then exclude reports at exactly 10 km from scoring.</p>
      <p>First · learned motion uses forecast errors to learn how to shift, tilt and bend patches within the fitted volume. Each week it combines the previous 91 days with earlier history. The change affects cells near the top 5% cutoff before the map is normalized. Movement off keeps the same daily activity and reporting adjustments. Earlier gated 3D shows that model’s own map and moving fit. Blue shows fitted geometry. It cannot establish physical motion or forecast event times.</p>
      <p>First · 10 directions is an exploratory comparison. It removes the two directions based on four and twelve years of forecast errors. The other ten learned weights stay unchanged.</p>
      <p>First · 6 directions is a retrospective follow-up. It also removes the four weekly directions. The remaining six apply a single 3D shift using data through 2023. The geometry stays fixed throughout the replay while the activity forecast updates daily.</p>
      <p>First · gated 3D compares the changes suggested by smaller and larger earthquakes for each fitted patch. Makoto Learn uses earlier years to learn how much to shift, tilt or bend a patch when those suggestions agree or disagree. The selected rule applies the projected change near the starting top 5% cutoff, then normalizes the whole map. Movement off sets the patch weights to zero. Both maps keep the same daily activity and reporting adjustments.</p>
      <p>First · local support and gated 3D update the fitted geometry each week using the previous 91 days. They give less weight to shape changes where the historical record is sparse. Activity still updates daily.</p>
      <p>First · no 10 km learns from earlier reporting patterns and the depth distribution of the fitted patches. First · calibrated adds interactions between activity, reporting and the fitted depth profile. The blue geometry is a model. It cannot identify fault motion or predict event times.</p>
      <p>The earlier adaptive fields use M4.0+ activity daily. Every 14 days they adjust patch position, slope and curvature using differences between expected and recorded months with earthquakes in each cell. They use the preceding 365 days and a 12-year history through 2023. Two-stage training learns activity first, then fits a shape change for hits and log score. Joint training learns activity and geometry together. Field held fixed disables only the shape change in the chosen model.</p>
      <p>Daily learning updates its weights only after a day ends. An input earns more weight when it gave the observed locations more probability. The model limits the effect of busy days.</p>
      <p>In Daily learning, Stable 3D and its muted fit supply the background. New activity fades with half-lives of 2 and 30 days. The model learns how strongly to favor similar depth profiles over radial spreading. Updates use epicenters and magnitudes only.</p>
      <p>Makoto Learn fitted the response to 65,251 earlier earthquakes in 2004–23. Each new epicenter can shift, tilt or bend nearby patches. The fitted rule stays fixed. Each day brings new contributors and older ones fade. The blue fit shows the strongest recent contributor worldwide. Select an epicenter to inspect its cell instead. The map combines all contributors over 90 days with the Combined background. Step disabled removes only the fitted shape change. Shape held fixed uses the same 3D inputs and was trained separately. Activity only omits the new 3D inputs.</p>
      <p>Evolving 3D starts with Makoto’s 1973–2023 volume. Each Monday it uses the previous week’s forecast errors to update patch activity, position, slope and curvature. The patch rates control keeps the shapes fixed. Daily learning and its controls use the original volume.</p>
      <p>Blue shows a fitted hypothesis. The model approximates how bending each patch changes the map using only the historical depths.</p>
      <p>The open page checks completed days and replays corrections. It catches up when reopened. The registered 2027 tests remain separate. This experiment stops before using any 2027 observations.</p>
      <p>These estimates cannot determine event times or physical causes. Learning can worsen a forecast.</p>
    </details>
  </div>`
  timeBar.innerHTML = `<div class="daily-date"><button id="daily-prev" aria-label="Previous forecast day">‹</button><input aria-label="Forecast date UTC" type="date" id="daily-date" min="2024-01-01" disabled><button id="daily-next" aria-label="Next forecast day">›</button></div>
  <div id="daily-chart"><div><span id="daily-trend-label">Daily learner · 3D share of recent activity</span><b id="daily-value"></b></div>
  <div class="daily-plot"><svg viewBox="0 0 1000 50" preserveAspectRatio="none" aria-hidden="true"><path id="daily-line"/></svg><input type="range" id="daily-scrub" min="0" max="0" value="0" disabled aria-label="Browse daily forecasts"></div><div class="daily-years" aria-hidden="true"><span>Jan 2024</span><span>Jan 2025</span><span id="daily-2026">Jan 2026</span><span id="daily-last"></span></div></div>
  <button id="daily-latest">Latest</button>`
  const arm = el<HTMLSelectElement>('daily-arm')
  const control = el<HTMLSelectElement>('response-control')
  const mode = el<HTMLSelectElement>('novel-mode')
  const requestedFit = params.get('fit')
  if (requestedFit && Array.from(mode.options).some((o) => o.value === requestedFit))
    mode.value = requestedFit
  // The worker never receives the observed depths. Apply the test filter
  // only after first-event identification and ranking are complete.
  const atTen = new Set(catalog.filter((e) => e.depth === 10).map((e) => e.id))
  const usesWarp = (fit = mode.value) => fit === 'warp' || fit === 'lean' || fit === 'six'
  const usesGate = (fit = mode.value) => fit === 'gate' || usesWarp(fit)
  const localSupport = (fit = mode.value) => fit === 'support' || usesGate(fit)
  const conditional = (fit = mode.value) => fit === 'clean' || fit === 'calibrated' || localSupport(fit)
  const novelArm = arm.querySelector<HTMLOptionElement>('[value=novel]')!
  const stillArm = arm.querySelector<HTMLOptionElement>('[value=still]')!
  const cleanControl = el<HTMLSelectElement>('clean-control')
  const oldControl = cleanControl.querySelector<HTMLOptionElement>('[value=earlier]')!
  const refitControl = cleanControl.querySelector<HTMLOptionElement>('[value=refit]')!
  if (!usesGate() && params.get('ref') === 'refit') cleanControl.value = 'refit'
  if (localSupport() && params.get('ref') === 'earlier') cleanControl.value = 'earlier'
  const earlier = () => localSupport() && cleanControl.value === 'earlier'
  const refitted = () => conditional() && !usesGate() && cleanControl.value === 'refit'
  const first = el<HTMLInputElement>('novel-first')
  const eligible = el<HTMLInputElement>('novel-eligible')
  eligible.checked = params.get('eligible') === '1'
  first.checked = eligible.checked || params.get('first') === '1'
  const historical = () => Object.hasOwn(novelLabels, arm.value)
  const wanted = params.get('control')
  if (wanted && Object.hasOwn(controls, wanted)) control.value = wanted
  const initial = params.get('arm')
  if (initial && Object.hasOwn(labels, initial)) arm.value = initial
  else if (localSupport()) arm.value = 'novel'
  const slider = el<HTMLInputElement>('daily-scrub'),
    calendar = el<HTMLInputElement>('daily-date')
  const status = el('daily-status')
  const weekly = () => Object.hasOwn(shapeLabels, arm.value)
  let geometryKey = '',
    hasGeometry = false
  let geometryText = 'The original blue fit stays fixed. Recent activity updates each day.'

  let latest = 0,
    target = Date.parse(params.get('day') ?? ''),
    trend: number[] = []
  if (!(target >= firstIssue && target % day === 0)) target = Infinity
  const requested = Number(params.get('cell'))
  let inspected =
    params.has('cell') && Number.isInteger(requested) && requested >= 0 && requested < cells.n
      ? requested
      : undefined
  let restoreFocus = inspected !== undefined
  let observer: ReturnType<typeof observeArchive> | undefined
  let alive = true,
    version = 0,
    ticket = 0,
    loading = true
  let feed: ArchiveState | undefined
  const hash = () => {
    const query = new URLSearchParams({ compare: 'learning' })
    if (Number.isFinite(target)) query.set('day', iso(target))
    if (arm.value !== 'learning') query.set('arm', arm.value)
    if (historical() && !conditional() && first.checked) query.set('first', '1')
    if (historical() && !conditional() && first.checked && eligible.checked) query.set('eligible', '1')
    if (historical() && mode.value !== 'separate') query.set('fit', mode.value)
    if (historical() && (refitted() || localSupport())) query.set('ref', cleanControl.value)
    if (arm.value === 'response' && control.value !== 'plain') query.set('control', control.value)
    if (inspected !== undefined && Number.isFinite(target)) query.set('cell', String(inspected))
    return '#backtest?' + query
  }
  let marks: Overlay = () => {}
  let layer: BacktestLayer = { ...trial.maps.stable.layer, outcomes: new Map(), overlay: () => {} }
  const worker = new Worker(new URL('./learning.worker.ts', import.meta.url), { type: 'module' })
  function send(request: Ask) {
    worker.postMessage(request)
  }
  function error() {
    status.hidden = false
    status.textContent = 'Daily forecast unavailable. Return to the fixed replay and reopen to retry.'
  }
  function feedStatus() {
    if (historical()) {
      el('daily-feed').textContent =
        'Historical replay · 2024–25. Fitted shapes cannot establish physical causes.'
      el('daily-retry').hidden = true
      return
    }
    if (!feed) return
    const label = {
      checking: 'Checking USGS…',
      offline: 'USGS unavailable. Using the last complete archive.',
      online: 'USGS connected. Updates after each UTC day.',
      paused: 'Updates paused before the reserved 2027 observations.',
    }
    el('daily-feed').textContent = label[feed.status] + ' Data through ' + date(feed.end - day) + '.'
    el('daily-retry').hidden = feed.status !== 'offline'
  }
  let responseReady: Promise<void> | undefined
  let novelReady: Promise<void> | undefined
  let revision = 0
  async function loadNovel(current: number) {
    const training = mode.value
    async function input(name: string) {
      const file = await fetch('./data/' + name)
      if (!file.ok) throw Error('Missing field input ' + name)
      return name.endsWith('.json') ? file.json() : file.arrayBuffer()
    }
    const filtered = conditional(training)
    const local = localSupport(training)
    const gated = usesGate(training)
    const motion = usesWarp(training)
    const [
      model,
      small,
      prior,
      rule,
      reporting,
      adjustment,
      supportRule,
      history,
      gateRule,
      quality,
      warpRule,
      errors,
    ] = await Promise.all([
      input('novel-model.json'),
      input('novel-small.bin'),
      input('novel-prior.bin'),
      filtered ? input('clean-model.json') : undefined,
      filtered ? input('clean-prior.bin') : undefined,
      local || training === 'calibrated' ? input('calibrated-model.json') : undefined,
      local ? input('support-model.json') : undefined,
      local ? input('support-prior.bin') : undefined,
      gated ? input('gate-model.json') : undefined,
      gated ? input('gate-quality.bin') : undefined,
      motion ? input('warp-model.json') : undefined,
      motion ? input('warp-prior.bin') : undefined,
    ])
    if (!alive || current !== revision || training !== mode.value) return
    const parameters =
      training === 'joint' ? { ...model, rules: { ...model.rules, novel: model.coupled } } : model
    // The ten-direction comparison drops both forecast-error modes.
    // The retrospective six-direction fit also drops every weekly mode.
    // Use the same weights for the map and the displayed patch geometry.
    const motionRule =
      training === 'lean' || training === 'six'
        ? {
            ...warpRule,
            model: {
              ...warpRule.model,
              weights: warpRule.model.weights.map((w: number, k: number) =>
                k < 2 || (training === 'six' && k >= 8) ? 0 : w,
              ),
            },
          }
        : warpRule
    send({
      type: 'novel',
      revision: current,
      base: Float64Array.from(trial.maps.starting.probability),
      fit: trial.volume,
      model: parameters,
      clean: filtered ? { rule, reporting } : undefined,
      adjustment,
      support: local ? { rule: supportRule, history } : undefined,
      gate: gated ? { rule: gateRule, quality } : undefined,
      warp: motion ? { rule: motionRule, errors } : undefined,
      small,
      prior,
    })
  }
  async function loadResponse() {
    const file = await fetch('./data/response-model.json')
    if (!file.ok) throw Error('Missing response model')
    const model: ResponseModel = await file.json()
    if (alive)
      send({
        type: 'response',
        base: Float64Array.from(trial.maps.starting.probability),
        fit: trial.volume,
        model,
      })
  }
  const go = (time: number) => {
    if (!alive) return
    const archived = historical()
    // Keep the training selector available to keyboards while the worker
    // builds a new field. A second selection supersedes the first one.
    el('novel-variant').hidden = !archived
    oldControl.text = usesWarp() ? 'Earlier gated 3D' : 'Earlier fixed refit'
    oldControl.disabled = oldControl.hidden = !localSupport()
    refitControl.disabled = refitControl.hidden = usesGate()
    if (oldControl.hidden && cleanControl.value === 'earlier') cleanControl.value = 'refit'
    if (refitControl.hidden && cleanControl.value === 'refit') cleanControl.value = 'off'
    novelArm.text = mode.value === 'six' ? '6 directions · fixed shift' : novelLabels.novel
    stillArm.text =
      usesWarp() && earlier() ? oldControl.text : mode.value === 'six' ? 'Movement off' : novelLabels.still
    const id = ++ticket
    if (!archived && (!latest || loading)) {
      target = time
      startArchive()
      return
    }
    const end = archived ? lastReplay : latest
    if (time !== target || !(archived || Object.hasOwn(responseLabels, arm.value))) inspected = undefined
    target = time >= end ? (archived ? end : Infinity) : Math.max(firstIssue, time)
    const t = Math.min(target, end)
    slider.max = String((end - firstIssue) / day)
    calendar.max = iso(end)
    el('daily-2026').hidden = archived
    el('daily-last').textContent = date(end)
    el('daily-latest').textContent = archived ? 'Last day' : 'Latest'
    slider.disabled = calendar.disabled = false
    calendar.value = iso(t)
    slider.value = String((t - firstIssue) / day)
    slider.setAttribute('aria-valuetext', date(t))
    el<HTMLButtonElement>('daily-prev').disabled = t === firstIssue
    el<HTMLButtonElement>('daily-next').disabled = t === end
    if (location.hash.startsWith('#backtest')) history.replaceState(null, '', hash())
    if (weekly() && !hasGeometry) {
      status.hidden = false
      status.textContent = 'Learning weekly changes to the 3D volume…'
      el('daily-info').hidden = true
    }
    const request: Ask = {
      type: 'map',
      id,
      time: t,
      arm: arm.value as Variant,
      cell: inspected,
      refit: archived && refitted(),
      earlier: archived && earlier(),
      eligible: archived && first.checked && eligible.checked,
      control: control.value as Control,
    }
    if (!archived && !Object.hasOwn(responseLabels, arm.value)) return send(request)
    if (!(archived ? novelReady : responseReady)) {
      status.hidden = false
      status.textContent = archived
        ? 'Preparing the 2024–25 adaptive field…'
        : 'Preparing the learned response…'
      el('daily-info').hidden = true
    }
    const ready = archived ? (novelReady ??= loadNovel(++revision)) : (responseReady ??= loadResponse())
    ready
      .then(() => {
        if (alive && (archived || !loading) && ticket === id) send(request)
      })
      .catch(() => {
        if (ready === novelReady) novelReady = undefined
        if (ready === responseReady) responseReady = undefined
        if (!alive || ticket !== id) return
        status.hidden = false
        status.textContent = 'Model unavailable. Choose another daily forecast.'
      })
  }
  function showFit(s: Snapshot) {
    el('response-pair').hidden = s.arm !== 'response'
    if (s.control) control.value = s.control
    const six = !!s.novel && mode.value === 'six'
    const step = s.novel?.since ?? Math.floor((s.time - firstIssue) / week)
    const key = s.geometry
      ? [
          version,
          s.response ? s.response.source?.id : six && !s.novel?.earlierGate ? 'fixed' : step,
          s.arm,
          s.response?.cell,
          s.response?.share,
          s.novel && mode.value,
          s.novel && cleanControl.value,
        ].join('/')
      : 'original'
    if (key === geometryKey) return
    geometryKey = key
    const volume = trial.directVolume
    el('daily-shape').hidden = !s.geometry
    el('response-global').hidden = s.response?.cell === undefined
    if (!s.geometry) {
      geometryText = 'The original blue fit stays fixed. Recent activity updates each day.'
      activate(volume)
      return
    }
    if (s.novel) {
      const primary = s.arm === 'novel'
      const { since, peak, earlierGate } = s.novel
      const changing = primary || earlierGate
      const learned = usesWarp()
      const when = date(since)
      const earlierFit =
        'Blue shows the earlier gated model’s own fit. The six-direction shift stays fixed throughout the replay.'
      geometryText =
        six && primary
          ? 'Blue shows a one-time shift fitted from data through 2023. The geometry stays fixed while activity updates daily.'
          : six && earlierGate
            ? earlierFit
            : changing
              ? 'The blue fit was updated on ' +
                when +
                ' using earlier epicenters. No new depths enter the update.'
              : earlier() || refitted()
                ? 'The control was retrained on the original geometry through 2023.'
                : 'Blue shows the pre-2024 volume. Only the shape update is disabled.'
      activate(changing ? updatedFit(trial.volume, s.geometry) : trial.volume)
      const description = el('shape-change')
      if (six && primary) {
        description.textContent =
          'Retrospective comparison. Six directions apply a one-time 3D shift from data through 2023. Geometry stays fixed. Activity updates daily.'
      } else if (six && earlierGate) {
        description.textContent = earlierFit
      } else if (earlierGate) {
        description.textContent =
          'Earlier gated 3D updated ' +
          when +
          '. Blue shows its own weekly fit from agreement between magnitude bands.'
      } else if (primary && mode.value === 'lean') {
        description.textContent =
          '3D field updated ' +
          when +
          '. This exploratory weekly fit uses the previous 91 days and earlier history. It omits the two forecast-error directions.'
      } else if (primary && learned) {
        description.textContent =
          '3D field updated ' +
          when +
          '. Makoto Learn uses forecast errors to shift, tilt and bend patches weekly using the previous 91 days and earlier history.'
      } else if (primary) {
        const update =
          mode.value === 'gate'
            ? 'Weekly update using the previous 91 days. Makoto Learn compares two magnitude bands and applies the change near the top 5% cutoff.'
            : localSupport()
              ? 'Makoto Learn adjusts the fit weekly using the previous 91 days.'
              : 'Makoto Learn adjusts the fitted patches every 14 days.'
        description.textContent = '3D field updated ' + when + '. ' + update
      } else if (earlier()) {
        description.textContent =
          'The earlier fixed refit uses the original reporting and activity features, fitted with shapes fixed.'
      } else if (usesGate()) {
        description.textContent =
          'All patch changes are disabled. Daily activity and reporting adjustments stay the same.'
      } else {
        description.textContent = refitted()
          ? 'Makoto Learn fitted the remaining weights again with shapes held fixed.'
          : 'Same trained rule and daily activity, with the pre-2024 shapes held fixed.'
      }
      const button = el('shape-focus')
      button.hidden = !changing || !peak
      if (changing && peak) {
        const { theta } = s.geometry
        const shifts = trial.volume.patches.map((p, j) => movement(p, theta, j))
        const [lat, lon] = trial.volume.patches[shifts.indexOf(Math.max(...shifts))].origin
        button.textContent = 'Inspect largest RMS shift · ' + peak.toFixed(2) + ' km →'
        button.onclick = () => focus(lat, lon, true)
      }
      const controlLabel = earlier()
        ? learned
          ? 'Show earlier gated 3D →'
          : 'Show earlier fixed refit →'
        : refitted()
          ? 'Show refitted control →'
          : usesGate()
            ? 'Turn movement off →'
            : 'Hold field fixed →'
      el('shape-toggle').textContent = primary
        ? controlLabel
        : six
          ? 'Use 6 directions →'
          : learned
            ? mode.value === 'lean'
              ? 'Use 10 directions →'
              : 'Use learned motion →'
            : mode.value === 'gate'
              ? 'Use gated 3D →'
              : 'Use adaptive field →'
      el('shape-toggle').onclick = () => {
        arm.value = primary ? 'still' : 'novel'
        go(target)
      }
      return
    }
    if (s.response) {
      const changing = s.arm === 'response'
      const { source, strength, cell, share } = s.response
      const caption =
        share === undefined
          ? 'Strongest worldwide'
          : 'Strongest recent source in cell ' + cell + ' · ' + pct(share) + ' of its probability'
      const shifted = changing && source && s.geometry.theta.some((x) => x !== 0)
      geometryText = shifted
        ? 'Blue shows the fitted response to one earlier epicenter. The map uses all contributors. The fit cannot establish a cause.'
        : s.arm === 'isotropic'
          ? 'Blue is for reference. Activity only uses the Combined background and no new 3D inputs.'
          : 'Blue shows the fixed pre-2024 fit. No new depths enter this map.'
      activate(shifted ? updatedFit(trial.volume, s.geometry) : trial.volume)
      const button = el('shape-focus')
      button.hidden = !source
      if (source) {
        button.textContent = `Inspect M${source.mag.toFixed(1)} · ${date(source.time)} →`
        button.onclick = () => focus(source.lat, source.lon, true)
      }
      const { theta } = s.geometry
      const shift = shifted
        ? trial.volume.patches.reduce((x, p, j) => Math.max(x, movement(p, theta, j)), 0)
        : 0
      el('shape-change').textContent = !source
        ? cell === undefined
          ? 'No active source.'
          : 'Only the background contributes in cell ' +
            cell +
            '. Changes elsewhere can still affect its rank.'
        : caption +
          '. ' +
          (shifted
            ? `Signed step ${strength > 0 ? '+' : ''}${pct(strength)}. Largest fitted RMS shift ${shift.toFixed(2)} km.`
            : changing
              ? 'This contributor leaves the fitted shape unchanged.'
              : s.arm === 'frozen'
                ? 'Same trained rule with only the shape step set to zero.'
                : s.arm === 'isotropic'
                  ? 'This retrained control omits the new 3D features.'
                  : 'The retrained control keeps the fitted shapes fixed.')
      el('shape-toggle').textContent = changing ? 'Show comparison map →' : 'Use learned response →'
      el('shape-toggle').onclick = () => {
        arm.value = changing ? control.value : 'response'
        go(target)
      }
      return
    }
    hasGeometry = true
    const flex = s.arm === 'flex'
    const shape = s.geometry
    const when = date(firstIssue + step * week)
    geometryText = flex
      ? 'Blue shows the fit for the week of ' +
        when +
        '. The update uses no new depths. The fit cannot establish a cause.'
      : 'Blue shows the original shapes with activity weights for the week of ' + when + '.'
    activate(step ? updatedFit(volume, shape, flex) : volume)
    el('shape-change').textContent = !step
      ? 'Initial 3D fit. The first weekly update is on 8 Jan 2024.'
      : flex
        ? 'Fit updated ' +
          when +
          '. Shifts measure how far each fitted patch moved from its original shape (RMS).'
        : 'Patch rates updated ' + when + '. Shapes remain fixed.'
    const button = el('shape-focus')
    button.hidden = !step || !flex
    if (step && flex) {
      const shifts = volume.patches.map((p, j) => movement(p, shape.theta, j))
      const largest = Math.max(...shifts)
      const [lat, lon] = volume.patches[shifts.indexOf(largest)].origin
      button.textContent = 'Inspect largest shift · ' + largest.toFixed(2) + ' km →'
      button.onclick = () => focus(lat, lon, true)
    }
    el('shape-toggle').textContent = flex ? 'Hold shapes fixed →' : 'Use evolving shapes →'
    el('shape-toggle').onclick = () => {
      arm.value = flex ? 'local' : 'flex'
      go(target)
    }
  }
  function inspectEvent(e: Pick<Example, 'lat' | 'lon'>, depth: boolean) {
    if (historical() || Object.hasOwn(responseLabels, arm.value)) {
      inspected = cells.index(e.lat, e.lon)
      go(target)
    }
    focus(e.lat, e.lon, depth)
  }
  el('response-global').onclick = () => {
    inspected = undefined
    go(target)
  }
  let chartKey = ''
  function chart(s: Snapshot) {
    const key = version + (s.novel ? '/field' : s.peak ? '/shape' : s.activity ? '/activity' : '/daily')
    const step = s.peak ? week / day : 1
    const values = s.peak ?? s.activity ?? trend
    const value = values[Math.floor((s.time - firstIssue) / day / step)]
    el('daily-value').textContent = s.peak ? value.toFixed(2) + ' km' : s.activity ? count(value) : pct(value)
    if (key === chartKey) return
    chartKey = key
    el('daily-trend-label').textContent = s.novel
      ? 'All recorded M4.8+ events on this day'
      : s.peak
        ? 'Evolving 3D · largest RMS shift'
        : s.activity
          ? 'M4.8+ events in the previous 90 days'
          : 'Daily learner · 3D share of recent activity'
    const lo = Math.min(...values) - 0.008,
      hi = Math.max(...values) + 0.008
    const x = (i: number) => ((1000 * i * step) / ((s.novel ? values : trend).length - 1)).toFixed(2)
    const y = (v: number) => ((50 * (hi - v)) / (hi - lo)).toFixed(2)
    const path = values
      .map((v, i) => (i && s.peak ? 'H' + x(i) + 'V' + y(v) : (i ? 'L' : 'M') + x(i) + ' ' + y(v)))
      .join('')
    el('daily-line').setAttribute('d', path + 'H1000')
  }
  function display(s: Snapshot) {
    chart(s)
    showFit(s)
    el('try-warp').hidden =
      el('try-gate').hidden =
      el('try-clean').hidden =
      el('try-novel').hidden =
      el('try-shape').hidden =
      el('try-response').hidden =
        s.arm !== 'learning'
    el('novel-help').hidden = !s.novel
    const filtered = !!s.novel?.filtered
    warpSummary.hidden = !filtered || !usesWarp()
    if (!warpSummary.hidden) {
      warpSummary.dataset.fit = mode.value
      showWarp()
    }
    gateSummary.hidden = !filtered || mode.value !== 'gate'
    if (!gateSummary.hidden) showGate()
    supportSummary.hidden = !filtered || mode.value !== 'support'
    if (!supportSummary.hidden) showSupport()
    el('clean-against').hidden = !filtered
    el('novel-filter').hidden = !s.novel || filtered
    el('novel-rerank').hidden = !s.novel || filtered || !first.checked
    if (s.novel)
      el('novel-help').textContent =
        s.novel.excluded === undefined
          ? 'Count only the first M4.8+ event per cell each UTC month. The map stays the same unless you rerank.'
          : 'First per cell this UTC month. Excluded ' +
            count(s.novel.excluded) +
            ' cells with M4.8+ events on earlier days this month. Both maps rank the remaining cells.'
    const { time, selected, shares } = s
    const events = filtered
      ? s.events.filter((e) => e.first && !atTen.has(e.id))
      : s.novel && first.checked
        ? s.events.filter((e) => e.first)
        : s.events
    if (filtered)
      el('novel-help').textContent =
        'First M4.8+ per cell this UTC month. Exclude exact 10 km reports after ranking. ' +
        count(s.novel!.excluded!) +
        ' previously active cells were ineligible.'
    if (!s.novel) inspected = s.response?.cell
    const chosen =
      inspected === undefined ? undefined : events.find((e) => cells.index(e.lat, e.lon) === inspected)
    const active = backtestLayer(cells, selected, [])
    const points = events.map((e) => ({ ...e, point: xyz(e.lat, e.lon) }))
    layer = {
      ...active,
      overlay(pen) {
        if (el<HTMLInputElement>('test-area').checked) active.overlay(pen)
      },
    }
    // Keep recorded epicenters above the tilted mesh, at surface coordinates.
    // A ring marks a change in hit status between the paired models.
    marks = ({ ctx, X, Y, front }) => {
      const hits = el<HTMLInputElement>('test-hits').checked,
        misses = el<HTMLInputElement>('test-misses').checked
      const visible = points
        .filter((e) => (e.hit ? hits : misses) && front(e.point))
        .map((e) => ({
          x: X(e.point),
          y: Y(e.point),
          mag: e.mag,
          hit: e.hit,
          changed: e.otherRank !== undefined,
          focused: e.id === chosen?.id,
        }))
      ctx.save()
      for (const p of visible) {
        // Four short ticks locate the inspected epicenter even if
        // both models agree. Only a complete ring marks a changed hit.
        if (p.focused && !p.changed) {
          ctx.beginPath()
          for (const sign of [-1, 1]) {
            ctx.moveTo(p.x + 7 * sign, p.y)
            ctx.lineTo(p.x + 14 * sign, p.y)
            ctx.moveTo(p.x, p.y + 7 * sign)
            ctx.lineTo(p.x, p.y + 14 * sign)
          }
          ctx.lineWidth = 4
          ctx.strokeStyle = '#07121b'
          ctx.stroke()
          ctx.lineWidth = 2
          ctx.strokeStyle = '#fff'
          ctx.stroke()
        }
        if (!p.changed) continue
        ctx.beginPath()
        ctx.arc(p.x, p.y, 11, 0, Math.PI * 2)
        ctx.lineWidth = 4
        ctx.strokeStyle = '#07121b'
        ctx.stroke()
        ctx.lineWidth = 2
        ctx.strokeStyle = '#fff'
        ctx.stroke()
      }
      ctx.restore()
      drawOutcomes(ctx, visible, 1.55)
    }
    const hits = events.filter((e) => e.hit).length
    const pending = !s.novel && time === latest
    const modelName =
      mode.value === 'six'
        ? '6 directions'
        : mode.value === 'lean'
          ? '10 directions'
          : mode.value === 'warp'
            ? 'Learned motion'
            : mode.value === 'gate'
              ? 'Gated 3D'
              : 'Moving'
    const controlTitle = earlier()
      ? oldControl.text
      : refitted()
        ? 'First · fixed refit'
        : usesGate()
          ? modelName + ' · movement off'
          : 'First · fixed shape'
    const name = filtered
      ? s.arm === 'novel'
        ? mode.selectedOptions[0].text
        : controlTitle
      : s.novel && mode.value === 'joint'
        ? s.arm === 'novel'
          ? 'Joint training'
          : 'Joint · field fixed'
        : labels[s.arm]
    status.hidden = true
    el('daily-info').hidden = false
    el('test-caption').textContent = name + ' · ' + date(time)
    el('daily-issue').textContent = date(time) + ' UTC'
    el('daily-observed').textContent =
      (pending ? 'Latest forecast · awaiting outcomes' : hits + ' of ' + events.length + ' events inside') +
      ' · M4.8+ in the top 5% of Earth'
    document.body.classList.toggle('unscored', pending)
    el('hit-total').textContent = String(hits)
    el('hit-word').textContent = hits === 1 ? 'hit' : 'hits'
    el('miss-total').textContent = String(events.length - hits)
    el('miss-word').textContent = events.length - hits === 1 ? 'miss' : 'misses'
    if (s.novel) {
      el('daily-inputs').replaceChildren()
      el('daily-context').textContent =
        `Daily activity includes ${count(s.novel.smaller)} smaller earthquakes (M4.0 to below M4.8) from the previous 90 days.`
    } else if (s.response) {
      const { background, active } = s.response
      el('daily-inputs').innerHTML =
        `<div class="daily-stack" aria-hidden="true"><i style="width:${pct(background)}"></i><i style="width:${pct(1 - background)}"></i></div>
        <div class="daily-mass"><span>Combined background</span><b>${pct(background)}</b><span>Recent activity</span><b>${pct(1 - background)}</b></div>`
      el('daily-context').textContent =
        `${count(active)} events from the previous 90 days contribute at rates learned from pre-2024 data.`
    } else if (shares) {
      const { fast, slow, stable, shape } = shares
      el('daily-inputs').innerHTML =
        `<div class="daily-stack" aria-hidden="true"><i style="width:${pct(1 - fast - slow)}"></i><i style="width:${pct(fast)}"></i><i style="width:${pct(slow)}"></i></div>
      <div class="daily-mass"><span>Background</span><b>${pct(1 - fast - slow)}</b><span>2-day memory</span><b>${pct(fast)}</b><span>30-day memory</span><b>${pct(slow)}</b></div>`
      el('daily-context').textContent =
        `${pct(shape)} of recent activity follows similar 3D depth profiles. Stable 3D supplies ${pct(stable)} of the background. The rest uses its muted fit.`
    }
    const prev = s.previous
    const gain = events.reduce((sum, e) => sum + (e.shapeLog ?? 0), 0)
    const shapeScore = events.length
      ? `Evolving 3D vs. patch rates alone · ${gain > 0 ? '+' : ''}${(gain / events.length).toFixed(6)} nats/event on this day.`
      : 'The two weekly models share the same patch rates.'
    const controlName = controls[s.control ?? 'plain']
    const reference = earlier()
      ? usesWarp()
        ? 'earlier gated 3D'
        : 'earlier fixed refit'
      : refitted()
        ? 'fixed refit'
        : usesGate()
          ? 'movement off'
          : 'fixed shape'
    const comparison = filtered
      ? modelName + ' vs. ' + reference
      : s.novel
        ? 'Adaptive field vs. field held fixed'
        : 'Learned response vs. ' + controlName
    const responseScore = events.length
      ? `${comparison} · ${gain > 0 ? '+' : ''}${(gain / events.length).toFixed(6)} nats/event today.`
      : `${comparison} · no paired events to score.`
    el('daily-update').textContent =
      s.arm === 'learning'
        ? prev
          ? `${count(s.trained)} earlier events scored. On ${date(time - day)}, ${prev.count} events ` +
            (prev.count
              ? `gave ${signed(prev.gain / prev.count)} nats/event against fixed weights.`
              : 'left the weights unchanged.')
          : 'Initial weights. The first update follows this day.'
        : {
            novel: responseScore,
            still: responseScore,
            response: responseScore,
            plain: responseScore,
            frozen: responseScore,
            isotropic: responseScore,
            flex: shapeScore,
            local: shapeScore,
            constant: 'Activity updates every day. The four model weights stay fixed.',
            radial: 'The model learns with radial spreading only. The background can still use Stable 3D.',
            muted: 'The model learns with radial spreading and the muted background.',
          }[s.arm]
    const flips = el('shape-flips')
    flips.replaceChildren()
    const changes = new Map<number, { first: (typeof events)[number]; n: number }>()
    for (const event of events) {
      if (event.otherRank === undefined) continue
      const row = changes.get(event.rank)
      if (row) row.n++
      else changes.set(event.rank, { first: event, n: 1 })
    }
    for (const { first: e, n } of changes.values()) {
      if (e.otherRank === undefined) continue
      const [from, to] =
        s.arm === 'flex' || s.arm === 'response' || s.arm === 'novel'
          ? [e.otherRank, e.rank]
          : [e.rank, e.otherRank]
      const btn = document.createElement('button')
      const change = e.shapeLog === 0 ? 'same probability' : signed(100 * Math.expm1(e.shapeLog!)) + '%'
      const name = n > 1 ? n + ' events' : 'M' + e.mag.toFixed(1)
      btn.textContent = `${name} · #${count(from)} → #${count(to)} · ${change}`
      btn.onclick = () => inspectEvent(e, true)
      flips.append(btn)
    }
    if (chosen && chosen.otherRank === undefined && chosen.shapeLog !== undefined) {
      const button = document.createElement('button')
      button.textContent = `Cell rank #${count(chosen.rank)} · Δlog ${signed(chosen.shapeLog)}`
      button.onclick = () => focus(chosen.lat, chosen.lon, true)
      flips.append(button)
    }
    const list = el('daily-list')
    list.replaceChildren()
    if (events.length) {
      const details = document.createElement('details')
      const title = document.createElement('summary')
      title.textContent = 'Inspect ' + events.length + ' epicenter' + (events.length === 1 ? '' : 's')
      details.append(title)
      for (const e of [...events].sort((a, b) => b.mag - a.mag)) {
        const btn = document.createElement('button')
        btn.className = e.hit ? 'hit' : 'miss'
        btn.textContent = `M${e.mag.toFixed(1)}  ${e.lat.toFixed(1)}°, ${e.lon.toFixed(1)}° · #${count(e.rank)}`
        if (e.shapeLog !== undefined) btn.textContent += ' · Δlog ' + signed(e.shapeLog)
        btn.onclick = () => inspectEvent(e, !!s.response || !!s.novel)
        details.append(btn)
      }
      list.append(details)
    } else if (pending) {
      const prevDay = document.createElement('button')
      prevDay.textContent = 'See last completed day →'
      prevDay.onclick = () => go(time - day)
      list.append(prevDay)
    }
    feedStatus()
    if (restoreFocus && chosen) focus(chosen.lat, chosen.lon, true)
    restoreFocus = false
    sync()
  }
  worker.onerror = error
  worker.onmessage = ({ data }: MessageEvent<Answer>) => {
    if (!alive) return
    if (data.type === 'error') {
      if (data.id !== undefined && data.id !== ticket) return
      if (data.revision !== undefined) {
        if (data.revision !== revision) return
        novelReady = undefined
        if (!historical()) return
      }
      console.warn(data.message)
      error()
      return
    }
    if (data.type === 'map') {
      if (data.id === ticket && (!loading || data.novel)) display(data)
      return
    }
    if (data.id !== version) return
    loading = false
    latest = data.end
    trend = data.trend
    if (!historical()) go(target)
  }
  calendar.onchange = () => go(Number.isFinite(calendar.valueAsNumber) ? calendar.valueAsNumber : target)
  let scrub = 0
  slider.oninput = () => {
    cancelAnimationFrame(scrub)
    scrub = requestAnimationFrame(() => go(firstIssue + day * +slider.value))
  }
  el('daily-latest').onclick = () => go(Infinity)
  el('daily-prev').onclick = () => go((historical() ? target : Math.min(latest, target)) - day)
  el('daily-next').onclick = () => go((historical() ? target : Math.min(latest, target)) + day)
  mode.onchange = () => {
    novelReady = undefined
    go(target)
  }
  arm.onchange = cleanControl.onchange = control.onchange = eligible.onchange = () => go(target)
  first.onchange = () => {
    if (!first.checked) eligible.checked = false
    go(target)
  }
  for (const [id, value] of [
    ['novel', 'novel'],
    ['response', 'response'],
    ['shape', 'flex'],
  ]) {
    el('try-' + id).onclick = () => {
      arm.value = value
      arm.focus()
      go(target)
    }
  }
  function inspect(example: Example, details: HTMLDetailsElement, against: Control = 'plain') {
    arm.value = 'response'
    control.value = against
    details.open = false
    target = Date.parse(example.issue)
    inspectEvent(example, true)
    el('test-panel').scrollTop = 0
  }
  const cleanStudy = el<HTMLDetailsElement>('clean-study')
  const supportStudy = el<HTMLDetailsElement>('support-study')
  const gateStudy = el<HTMLDetailsElement>('gate-study')
  const warpStudy = el<HTMLDetailsElement>('warp-study')
  const openFiltered = (training: string) => {
    if (mode.value !== training) novelReady = undefined
    mode.value = training
    arm.value = 'novel'
    arm.focus({ preventScroll: true })
    go(target)
    el('test-panel').scrollTop = 0
  }
  for (const training of ['warp', 'gate']) {
    el('try-' + training).onclick = () => {
      cleanControl.value = 'off'
      openFiltered(training)
    }
  }
  el('try-clean').onclick = () => openFiltered('support')
  function inspectFiltered(
    event: Example & { cell: number },
    reference: 'off' | 'refit' | 'earlier',
    training: 'clean' | 'calibrated' | 'support' | 'gate' | 'warp' | 'lean' | 'six',
  ) {
    cleanControl.value = reference
    // An example can link to a predecessor from the newer study.
    warpStudy.open = gateStudy.open = supportStudy.open = cleanStudy.open = false
    target = Date.parse(event.issue)
    inspected = event.cell
    openFiltered(training)
    focus(event.lat, event.lon, true)
  }
  const warpSummary = el<HTMLButtonElement>('warp-summary')
  const showWarp = warpResults(warpStudy, inspectFiltered, warpSummary)
  const gateSummary = el<HTMLButtonElement>('gate-summary')
  const showGate = gateResults(gateStudy, inspectFiltered, gateSummary)
  const supportSummary = el<HTMLButtonElement>('support-summary')
  const showSupport = supportResults(supportStudy, inspectFiltered, supportSummary)
  cleanResults(cleanStudy, inspectFiltered)
  const fieldStudy = el<HTMLDetailsElement>('novel-study')
  novelResults(fieldStudy, (event, training) => {
    if (mode.value !== training) novelReady = undefined
    mode.value = training
    arm.value = 'novel'
    first.checked = true
    eligible.checked = false
    fieldStudy.open = false
    target = Date.parse(event.issue)
    inspected = event.cell
    go(target)
    focus(event.lat, event.lon, true)
    el('test-panel').scrollTop = 0
  })
  const deformation = el<HTMLDetailsElement>('deformation-study')
  deformation.ontoggle = async () => {
    if (!deformation.open) return
    deformation.ontoggle = null
    const list = el('deformation-examples')
    try {
      const file = await fetch('./data/deformation-audit.json')
      if (!file.ok) throw Error('Missing deformation audit')
      type Change = Example & { frozenRank: number; rank: number }
      const { examples }: { examples: Record<'closestMiss' | 'largestNearChange', Change> } =
        await file.json()
      if (!alive) return
      list.replaceChildren()
      for (const [label, event] of [
        ['South of Fiji · miss', examples.closestMiss],
        ['Colombia · hit', examples.largestNearChange],
      ] as const) {
        const button = document.createElement('button')
        button.textContent = label + ' · ' + count(event.frozenRank) + ' → ' + count(event.rank)
        button.onclick = () => inspect(event, deformation, 'frozen')
        list.append(button)
      }
    } catch {
      if (alive) list.textContent = 'Archived ranks unavailable.'
    }
  }
  const losses = el<HTMLDetailsElement>('loss-study')
  losses.ontoggle = async () => {
    if (!losses.open) return
    losses.ontoggle = null
    const list = el('loss-examples')
    try {
      const file = await fetch('./data/response-audit.json')
      if (!file.ok) throw Error('Missing audit')
      type Change = Example & { cell: number; ranks: Record<'constant' | 'flex' | 'response', number> }
      const { rows }: { rows: Change[] } = await file.json()
      if (!alive) return
      list.replaceChildren()
      const seen = new Set<string>()
      for (const row of rows) {
        const key = row.issue + '/' + row.cell
        if (seen.has(key)) continue
        seen.add(key)
        const n = rows.filter((r) => r.cell === row.cell && r.issue === row.issue).length
        const button = document.createElement('button')
        const { constant, flex, response } = row.ranks
        button.textContent =
          row.issue + (n > 1 ? ' ×' + n : '') + ' · ' + [constant, flex, response].join(' → ')
        button.onclick = () => inspect(row, losses)
        list.append(button)
      }
    } catch {
      if (alive) list.textContent = 'Archived ranks unavailable.'
    }
  }
  const study = el<HTMLDetailsElement>('response-study')
  study.ontoggle = async () => {
    if (!study.open) return
    study.ontoggle = null
    try {
      const file = await fetch('./data/response-score.json')
      if (!file.ok) throw Error('Missing scores')
      const data: ResponseStudy = await file.json()
      if (!alive) return
      el('response-results').innerHTML = responseResults(data)
      const { plain, frozen, isotropic } = data.replay.examples
      for (const [label, example, against] of [
        ['Four hits vs. fixed shape', plain.gained, 'plain'],
        ['Hit vs. activity only', isotropic.gained, 'isotropic'],
        ['Shape step gain', frozen.logGain, 'frozen'],
        ['Shape step loss', frozen.logLoss, 'frozen'],
      ] as const) {
        if (!example) continue
        const button = document.createElement('button')
        button.textContent = `${label} · ${example.issue} →`
        button.onclick = () => inspect(example, study, against)
        el('response-examples').append(button)
      }
    } catch {
      if (alive) el('response-results').textContent = 'Response scores unavailable.'
    }
  }
  el('daily-retry').onclick = () => observer?.retry()
  const catalogRows = catalog.map(({ id, time, lat, lon, mag }) => ({
    id,
    time: Date.parse(time),
    lat,
    lon,
    mag,
  }))
  send({
    type: 'start',
    fit: trial.directVolume,
    seeds: { stable: trial.maps.stable.probability, muted: trial.maps.stableMuted.probability },
    catalog: catalogRows,
  })
  fetch('./data/learning-score.json')
    .then((r) => r.json())
    .then((data) => {
      if (alive) el('daily-results').innerHTML = results(data)
    })
    .catch(() => {
      if (alive) el('daily-results').textContent = 'Replay scores unavailable.'
    })
  fetch('./data/deform-score.json')
    .then((r) => r.json())
    .then((data) => {
      if (!alive) return
      el('shape-results').innerHTML = shapeResults(data)
      const examples = {
        gain: data.replay.examples.local.logGain,
        loss: data.replay.examples.local.logLoss,
        hit: { issue: '2026-10-03', lat: 20.6723, lon: 93.4931 },
        cut: data.extension.examples.local.gained,
      }
      for (const [k, example] of Object.entries(examples)) {
        el('shape-' + k).onclick = () => {
          arm.value = 'flex'
          el('shape-results').closest('details')!.open = false
          go(Date.parse(example.issue))
          focus(example.lat, example.lon, true)
          el('test-panel').scrollTop = 0
        }
      }
    })
    .catch(() => {
      if (alive) el('shape-results').textContent = 'Shape scores unavailable.'
    })
  let archiveRequested = false
  function startArchive() {
    if (archiveRequested) return
    archiveRequested = true
    status.hidden = false
    status.textContent = 'Replaying earlier forecasts…'
    el('daily-info').hidden = true
    fetch(yearUrl)
      .then((r) => r.text())
      .then((csv) => {
        if (!alive) return
        observer = observeArchive(csv, (state) => {
          const change = feed?.events !== state.events || feed.end !== state.end
          feed = state
          if (change) {
            loading = true
            if (latest && !historical()) {
              status.hidden = false
              status.textContent = 'Updating from revised observations…'
            }
            hasGeometry = false
            send({ type: 'catchup', id: ++version, events: state.events, end: state.end, evolve: weekly() })
          } else feedStatus()
        })
      })
      .catch(() => {
        archiveRequested = false
        if (alive && !historical()) error()
      })
  }
  go(target)
  return {
    hash,
    geometryNote: () => geometryText,
    layer: () => layer,
    marks: (pen) => marks(pen),
    stop() {
      alive = false
      cancelAnimationFrame(scrub)
      observer?.stop()
      worker.terminate()
      document.body.classList.remove('daily', 'unscored')
      tab.href = '#backtest?compare=learning'
      tab.textContent = 'Daily learning →'
      body.hidden = timeBar.hidden = true
      body.replaceChildren()
      timeBar.replaceChildren()
    },
  }
}
