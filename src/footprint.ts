// The 2024–25 replay never reads the live feed. Only the fixed, pre-2024
// probability maps determine the shaded cells, independently of the filters.
import { count, type Quake } from './catalog.ts'
import { Cells } from './outlook.ts'
import { backtestLayer, type BacktestLayer } from './backtest-layer.ts'
import { signals, explain, type Discovery } from './discovery.ts'
import type { Fit } from './subsurface.ts'
import { get } from './overlays.ts'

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
interface Test extends Scores {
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
type Source = 'trained' | 'original' | 'history' | 'depth'
export type Question = 'history' | 'original' | 'depth' | 'first'
const labels: Record<Source, string> = {
  trained: 'Trained 3D',
  original: 'First 3D fit',
  history: 'History only',
  depth: 'Fixed depth',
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
  info: FitInfo
  volume: Fit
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
  const probability = Float32Array.from({ length: cells.n }, (_, i) => view.getFloat32(4 * (offset + i), true))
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
  const [first, info, bytes, discovery, volume, results, forecasts, features, diagnosis, attribution] =
    await Promise.all([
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
    ])
  const events = catalog.filter((e) => e.time >= '2024' && e.time < '2026' && e.mag >= 4.8)
  const cells = new Cells(first.bands)
  const original = decode(cells, bytes, first.selected, events)
  const history = decode(cells, bytes, first.selected, events, cells.n)
  const trained = decode(cells, forecasts.slice(0, 8 * cells.n), first.selected, events)
  const depth = decode(cells, forecasts.slice(4 * cells.n), first.selected, events, cells.n)
  const maps = { trained, original, history, depth }
  const pairs: Trial['pairs'] = {
    history: { scores: results.againstHistory, left: 'trained', right: 'history' },
    original: { scores: results.againstOriginal, left: 'trained', right: 'original' },
    depth: { scores: results.againstConstantDepth, left: 'trained', right: 'depth' },
    first: { scores: first, left: 'original', right: 'history' },
  }
  const hits = (r: Result) => events.filter((e) => r.layer.outcomes.get(e)).length
  const last = discovery.windows.at(-1)!
  if (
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
    discovery,
    diagnosis,
    attribution,
    maps,
    pairs,
    signal: signals(discovery, features, history.probability, trained.probability),
  }
}

const $ = (id: string) => document.getElementById(id)!
const rate = (n: number, d: number) => ((100 * n) / d).toFixed(1) + '%'
const signed = (v: number, digits = 0) => (v > 0 ? '+' : '') + v.toFixed(digits)

// The search grid contains validation outcomes only. Exploring it cannot
// change either fitted map, the 5% area or the 2024–25 score.
export function searchReport(t: Trial) {
  const { selected, candidates } = t.discovery
  const best = candidates[selected]
  const view = $('test-training')
  const pieces = candidates
    .map(({ design, strength, hits, history }, i) => {
      const k = hits - history
      const label = design.capacity + ' events, ' + design.along + '× length, ' + strength * 100 + '% strength'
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

export function report(t: Trial, question: Question, other: boolean) {
  const { scores: s, left, right } = comparison(t, question)
  const a = labels[left],
    b = labels[right]
  const hits = other ? s.historyHits : s.hits
  $('test-percent').textContent = rate(hits, s.events)
  $('test-caption').textContent = (other ? b : a) + ' · ' + rate(hits, s.events) + ' globally'
  $('test-global').textContent = count(hits) + ' of ' + count(s.events) + ' inside'
  $('test-outside').textContent = count(s.events - hits) + ' outside'
  $('test-meter').style.setProperty('--share', rate(hits, s.events))
  $('test-empty').textContent =
    count(other ? s.historyEmpty : s.empty) + ' of ' + count(s.selected) + ' shaded cells had no M4.8+ event.'
  const { groups, proximity, concentration, nats } = t.diagnosis
  const g = groups.geometryOnly,
    h = groups.historyOnly
  const audit = t.attribution
  const why =
    question === 'first'
      ? `<p>At the 5% cutoff, only ${g.occupied} of ${g.cells} added cells held events, versus ${h.occupied} removed cells. The share deeper than 70 km accounted for about ${Math.round(-audit.effects[1].hits)} lost hits in a later analysis. <a href="#backtest/us6000qvbw?compare=first">See a near miss →</a></p>`
      : question === 'depth'
        ? '<p>The control refits the same locations at 30 km. Measured depths gave a few extra hits, but no clear overall advantage.</p>'
        : question === 'original'
          ? '<p class="test-summary">The new fit learned from more depths and used earlier forecast accuracy to select the geometry. <a href="#backtest/us6000pxvx?compare=original">See a recovered hit →</a></p>'
          : '<p class="test-summary">History had more hits. Trained 3D had a better log score. <a href="#backtest?compare=depth">Is depth the reason?</a></p>'
  $('test-comparison').innerHTML =
    `<span>${a} ${rate(s.hits, s.events)}</span> vs ${b} ${rate(s.historyHits, s.events)}.<br>${count(s.geometryOnly)} gained · ${count(s.historyOnly)} lost · <b>${signed(s.hits - s.historyHits)} net hits</b>`
  $('test-context').innerHTML = why
  const [low, high] = s.bootstrap.interval
  const conf = s.bootstrap.hitRateInterval
  const caveat = conf && conf[0] <= 0 && conf[1] >= 0 ? 'The hit rate difference is uncertain.' : ''
  $('test-analysis').innerHTML = `
    <table><thead><tr><th>Period</th><th>${a}</th><th>${b}</th></tr></thead><tbody>
    ${Object.entries({ ...s.years, 'Both years': s })
      .map(
        ([key, v]) =>
          `<tr><td>${key}</td><td>${rate(v.hits, v.events)}</td><td>${rate(v.historyHits, v.events)}</td></tr>`,
      )
      .join('')}</tbody></table>
    ${conf ? `<p>95% block interval for the hit rate difference, ${signed(conf[0] * 100, 2)} to ${signed(conf[1] * 100, 2)} percentage points. ${caveat}</p>` : ''}
    <p>${a} vs ${b} across all cells. The log score changed by ${signed(s.gain, 4)} nats per event. The 95% block interval runs from ${signed(low, 4)} to ${signed(high, 4)}.</p>
    <p>One event per cell per month gives ${signed(s.firstPerMonth.gain, 4)}. Omitting exact 10 km depths gives ${signed(s.withoutTen.gain, 4)}.</p>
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
    <p><a href="./data/discovery-score.json" download>Scores ↓</a> · <a href="./data/discovery-model.json" download>Model ↓</a> · <a href="./data/discovery.bin" download>Maps ↓</a> · <a href="./data/discovery-volume.json" download>3D fit ↓</a></p>`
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
    <p>Rank ${count(r.rank[i])} of ${count(s.cells)}. The first ${count(s.selected)} cells are shaded.</p>
    <p>${labels[left]} gave this cell ${ratio < 0.01 ? 'under 0.01' : ratio.toFixed(2)}× the probability assigned by ${labels[right]}.</p>
    <div class="test-ranks">${[left, right].map((k) => `<span class="${t.maps[k].layer.outcomes.get(event) ? 'hit' : 'miss'}">${labels[k]} <b>#${count(t.maps[k].rank[i])}</b></span>`).join('')}</div>`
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
