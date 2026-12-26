import './style.css'
import {
  createIcons,
  ChartNoAxesCombined,
  Box,
  Database,
  ArrowUpRight,
  Globe,
  ChevronDown,
  SlidersHorizontal,
  X,
  Layers,
  RotateCcw,
  Plus,
  Minus,
  LocateFixed,
  Maximize,
  Play,
  Pause,
  Mouse,
  Scan,
  RadioTower,
  Waves,
  Rotate3d,
  SunMoon,
  History,
  Plane,
} from 'lucide'
import csvUrl from '../data/catalog.csv?url'
import recentUrl from '../data/confirm-2026.csv?url'
import {
  dot,
  count,
  parseCatalog,
  prepare,
  R,
  rad,
  route,
  xyz,
  type Quake,
  type Feature,
  type Model,
  type XYZ,
} from './catalog.ts'
import { initial, makeGlobe, $, type Layers as MapLayers } from './globe.ts'
import { results, type Study } from './results.ts'
import './research.css'
import './now.css'
import './notice.css'
import './atlas.css'
import './footprint.css'
import {
  loadTrial,
  report,
  searchReport,
  comparison,
  names,
  explainOutcome,
  type Question,
  type Trial,
} from './footprint.ts'
import { live, type LocalChance } from './live.ts'
import { inside, radius, type Fit, type Surface } from './subsurface.ts'
import { slabMesh, type SlabData, type SlabMesh } from './slabs.ts'
import type { Source } from './source.ts'
import type { View } from './earth.ts'
import { filters } from './filters.ts'
import { showInfo, showEvent, showSection } from './sections.ts'
import { fill, fills, get, stations, type Fill, type Overlay } from './overlays.ts'
import type { Live } from './pulses.ts'
import { card, flash, week, type Place } from './now.ts'
import { watch } from './realtime.ts'
import { circle, label } from './ahead.ts'
import { day } from './feed.ts'
import { named, notice, outlines, type Named, type Past } from './notice.ts'
import type { Raised } from './signals.ts'

createIcons({
  icons: {
    ChartNoAxesCombined,
    Box,
    Database,
    ArrowUpRight,
    Globe,
    ChevronDown,
    SlidersHorizontal,
    X,
    Layers,
    RotateCcw,
    Plus,
    Minus,
    LocateFixed,
    Maximize,
    Play,
    Pause,
    Mouse,
    Scan,
    RadioTower,
    Waves,
    Rotate3d,
    SunMoon,
    History,
    Plane,
  },
})
const regions: [string, number, number, number][] = [
  ['Global view', initial.lat, initial.lon, initial.zoom],
  ['Tonga & Kermadec', -20.5, -178.2, 4],
  ['Kamchatka', 54.45, 161.69, 5],
  ['Japan', 38, 141, 4.8],
  ['Indonesia', -6.5, 124, 2.6],
  ['Philippines', 10, 124, 4.2],
  ['New Zealand', -39, 174, 4.6],
  ['Andes', -22, -70, 2.55],
  ['Alaska & Aleutians', 55, -162, 2.9],
  ['California', 36, -120, 5],
  ['Mediterranean', 38, 23, 2.8],
  ['Mid-Atlantic Ridge', 11, -35, 1.65],
  ['Mariana Islands', 18, 145.8, 4],
  ['Antarctica', -85, 0, 2.8],
]
const checked = (key: string) => $<HTMLInputElement>(key).checked
async function main() {
  const [csv, model, early, study]: [string, Model, { nodes: Feature[]; nodes_no_ten: Feature[] }, Study] =
    await Promise.all([
      fetch(csvUrl).then((r) => r.text()),
      fetch('./data/model.json').then((r) => r.json()),
      fetch('./data/early.json').then((r) => r.json()),
      fetch('./data/occurrence.json').then((r) => r.json()),
    ])
  const models = [model.nodes, early.nodes, early.nodes_no_ten].map((nodes) => prepare(nodes))
  let levels = models[0]
  const events = parseCatalog(csv, model.nodes)
  if (events.length !== model.train + model.test) throw new Error('Inconsistent catalog and fitted model')
  const layers: MapLayers = { events: [], plates: true, features: [], bend: false, intersections: false }
  const globe = await makeGlobe(layers, events, select, choose)
  $('loading').hidden = true
  document.body.classList.add('ready')
  $('daylight-row').hidden = !globe.gpu
  let trial: Trial | undefined
  let otherMap = false
  let question: Question = 'history'
  function activeMap(t: Trial) {
    const pair = t.pairs[question]
    return otherMap ? pair.right : pair.left
  }
  function trialHash(item?: Feature | Quake) {
    const suffix = item && 'mag' in item ? '/' + encodeURIComponent(item.id) : ''
    const params = new URLSearchParams()
    if (question !== 'history') params.set('compare', question)
    if (otherMap) params.set('map', 'other')
    if (!item && layers.cut?.lat === regions[1][1] && layers.cut.lon === regions[1][2])
      params.set('cut', 'tonga')
    return '#backtest' + suffix + (params.size ? '?' + params : '')
  }
  let pending = 0
  function inScope() {
    let list = trial?.events ?? events
    if (trial && checked('test-changes')) {
      const { geometry, history } = comparison(trial, question)
      list = list.filter((e) => geometry.layer.outcomes.get(e) !== history.layer.outcomes.get(e))
    }
    const c = layers.cut
    if (!c) return list
    const center = xyz(c.lat, c.lon)
    return list.filter((e) => inside(e.point, center))
  }
  let filtered = events
  let filling = 0
  let recent: Live[] = []
  let level = 2,
    focus: XYZ | undefined
  let forecast: Overlay | undefined
  let localChance: LocalChance | undefined
  let fit: Fit | undefined
  let slabs: SlabMesh | undefined
  let before: View = { ...initial }
  let previousRegion = regions[0][0]
  let generation = 0
  let builder: Worker | undefined
  let atlas: Fit | undefined
  let loadingAtlas = true
  get<Fit>('structures.json')
    .then((learned) => {
      atlas = learned
    })
    .catch((error) => console.warn(error))
    .finally(() => {
      loadingAtlas = false
      // A direct link can load the trial before the atlas has arrived.
      if (!fit) activateFit()
    })
  function activateFit(next = atlas) {
    if (next === fit && builder) return
    // Each worker caches a density grid by location. Changing the fit also
    // invalidates a cut at exactly the same coordinates and density level.
    builder?.terminate()
    builder = undefined
    layers.cloud = undefined
    fit = next
    if (fit) {
      $('learning').textContent = 'makoto-learn · ' + fit.fit.years.join('–')
      try {
        const worker = new Worker(new URL('./geometry.worker.ts', import.meta.url), { type: 'module' })
        builder = worker
        worker.onmessage = ({
          data,
        }: MessageEvent<{ cloud: Float32Array } | { id: number; surface: Surface }>) => {
          if (worker !== builder) return
          if ('cloud' in data) layers.cloud = data.cloud
          else if (data.id === generation && layers.cut) {
            layers.surface = data.surface
            $('cut-status').textContent = data.surface.triangles.length
              ? ''
              : 'No volume at this level. Try a lower density.'
          } else return
          globe.draw()
        }
        worker.onerror = () => {
          if (worker !== builder) return
          worker.terminate()
          builder = undefined
          $('learning').textContent = $('cut-status').textContent = 'Could not draw the learned volume.'
        }
        worker.postMessage({ fit })
      } catch (error) {
        console.warn(error)
        builder?.terminate()
        builder = undefined
        $('learning').textContent = 'Could not draw the learned volume.'
      }
    } else {
      $('learning').textContent = loadingAtlas ? 'Loading learned geometry…' : 'Learned geometry unavailable.'
    }
    rebuild()
    if (layers.selected) detail()
    globe.draw()
  }
  function rebuild() {
    const id = ++generation
    layers.surface = undefined
    const cut = layers.cut
    if (!cut) return
    $('cut-status').textContent = 'Tracing the learned volume…'
    if (!builder) {
      $('cut-status').textContent = $('learning').textContent
      return
    }
    builder.postMessage({ id, lat: cut.lat, lon: cut.lon, level: +$<HTMLSelectElement>('density').value })
  }
  $('density').onchange = () => {
    rebuild()
    globe.draw()
  }
  function setRegion(name: string) {
    $('region').querySelector('span')!.textContent = name
    document
      .querySelectorAll('#locations button')
      .forEach((b) => b.setAttribute('aria-pressed', String(b.textContent === name)))
  }
  function cutaway(lat: number, lon: number, title: string, keepPick = false) {
    const view = globe.view
    if (!layers.cut) {
      before = { lat: view.lat, lon: view.lon, zoom: view.zoom }
      previousRegion = $('region').querySelector('span')!.textContent!
    }
    if (!keepPick) select()
    mobile(false)
    locations(false)
    $('controls').scrollTop = 0
    const next = { lat, lon, tilt: layers.cut?.tilt ?? 64, turn: layers.cut?.turn ?? 24 }
    globe.focus(next, { lat, lon, zoom: 1 })
    $('cut-caption').textContent = title + ' · ' + radius + ' km radius'
    setRegion(title)
    $('cutaway').setAttribute('aria-pressed', 'true')
    $('cutaway').querySelector('span')!.textContent = 'Exit cutaway'
    $('cut-info').hidden = $('density-controls').hidden = false
    $('example').hidden = true
    document.body.classList.add('cut')
    $<HTMLInputElement>('learned').checked = true
    geometryNote()
    if (trial && location.hash.startsWith('#backtest'))
      history.replaceState(null, '', trialHash(layers.selected))
    rebuild()
    scope(inScope())
  }
  function leaveCut() {
    if (!layers.cut) return
    generation++
    globe.focus(undefined, before)
    layers.surface = undefined
    $('cutaway').setAttribute('aria-pressed', 'false')
    $('cutaway').querySelector('span')!.textContent = '3D cutaway'
    $('cut-info').hidden = $('density-controls').hidden = true
    $('example').hidden = false
    document.body.classList.remove('cut')
    geometryNote()
    setRegion(previousRegion)
    select()
    scope(inScope())
  }
  $('cutaway').onclick = () => {
    if (layers.cut) return leaveCut()
    const { lat, lon } = globe.view
    const target = layers.selected
    if (target && 'mag' in target) cutaway(target.lat, target.lon, 'Selected event')
    else if (target) cutaway(...target.center, 'Selected group')
    else
      cutaway(
        lat,
        lon,
        $('region').querySelector('span')!.textContent === 'Global view'
          ? 'Map center'
          : $('region').querySelector('span')!.textContent!,
      )
  }
  // Raised places on the Explorer, and the one a reader picked, by cell.
  let places: Place[] = []
  let picked = -1
  // Places with high odds this week.
  let likely: Named[] = []
  const modal = document.querySelector('dialog')!
  const panel = $('inspect')
  const mobile = (open: boolean) => {
    $('controls').classList.toggle('open', open)
    $('mobile').setAttribute('aria-expanded', String(open))
  }
  const locations = (open: boolean) => {
    $('locations').hidden = !open
    $('region').setAttribute('aria-expanded', String(open))
    if (open) mobile(false)
  }
  function sync() {
    const replay = document.body.classList.contains('replaying')
    layers.forecast = !trial && checked('raised') && !replay ? forecast : undefined
    const cut = layers.cut
    $('cut-odds').textContent = cut && layers.forecast && localChance ? localChance(cut.lat, cut.lon) : ''
    layers.comparison = checked('slab-lines') ? slabs : undefined
    layers.learned = checked('learned')
    $('structure').classList.toggle('muted', !layers.learned)
    layers.plates = checked('plates')
    if (trial) {
      const active = trial.maps[activeMap(trial)].layer
      layers.backtest = checked('test-area') ? active : { ...active, overlay: () => {} }
      const hits = checked('test-hits'),
        misses = checked('test-misses')
      layers.events = filtered.filter((e) => (active.outcomes.get(e) ? hits : misses))
    } else {
      layers.backtest = undefined
      layers.events = checked('quakes') ? filtered : []
    }
    document.body.classList.toggle('mapped', !!layers.forecast)
    layers.live = checked('live-quakes') ? recent : []
    layers.raised = checked('raised') ? places : []
    layers.picked = picked
    layers.raisedColor = layers.sparks = undefined
    layers.daylight = checked('daylight')
    layers.bend = !trial && checked('features')
    layers.intersections = !trial && checked('intersections')
    layers.features = layers.bend || layers.intersections ? levels[level] : []
    $('heat-key').hidden = !layers.bend
    $('level-controls').hidden = !layers.features.length
    document
      .querySelectorAll('#levels button')
      .forEach((b, i) => b.setAttribute('aria-pressed', String(i === level)))
    layers.glass = checked('glass-earth')
    remark()
    shade()
    globe.draw()
  }
  // Colored cells load on demand. A later choice wins if loads overlap.
  async function shade() {
    const kind = trial ? '' : ($<HTMLSelectElement>('fill').value as Fill | '')
    const turn = ++filling
    $('fill-key').hidden = !kind
    if (!kind) {
      layers.fill = undefined
      return
    }
    const { overlay, top } = await fill(kind, filtered)
    if (turn !== filling) return
    const { ends, about } = fills[kind]
    $('fill-key').innerHTML = `<div></div><span>${ends[0]}</span><span>${top || ends[1]}</span><p>${about}</p>`
    layers.fill = overlay
    globe.draw()
  }
  const marks: Partial<Record<string, Overlay>> = {}
  async function mark(id: string, make: () => Promise<Overlay>) {
    if (checked(id)) marks[id] ??= await make()
    remark()
    globe.draw()
  }
  /** The raised place whose circle holds the center of this one, if any. */
  const same = (a: Named, list: Raised[]) =>
    list.find((b) => dot(xyz(a.lat, a.lon), b.point) > Math.cos(circle / R))
  function remark() {
    layers.marks = ['stations'].flatMap((key) => (checked(key) && marks[key] ? [marks[key]!] : []))
    // This week's odds say nothing about a replayed day, and a red circle
    // already marks its place.
    if (trial || document.body.classList.contains('replaying') || !checked('raised')) return
    const bare = likely.filter((a) => !same(a, layers.raised ?? []))
    if (bare.length) layers.marks.push(outlines(bare))
  }
  $('stations').onchange = () => mark('stations', stations)
  $('slab-lines').onchange = async () => {
    if (!slabs && checked('slab-lines')) {
      try {
        slabs = slabMesh(await get<SlabData>('slab2.json'))
      } catch (error) {
        console.warn(error)
        $<HTMLInputElement>('slab-lines').checked = false
        $('slab-lines').parentElement!.append('Unavailable')
      }
    }
    sync()
    detail()
  }
  $('learned').onchange = () => sync()
  $('glass-earth').onchange =
    $('fill').onchange =
    $('live-quakes').onchange =
    $('raised').onchange =
    $('daylight').onchange =
      () => sync()
  function detail() {
    const target = layers.selected
    panel.hidden = !target
    $('test-panel').hidden = !trial || !!target
    document.querySelector<HTMLElement>('.side')!.hidden = Boolean(target)
    if (!target) return
    if ('plane' in target) {
      const run = levels === models[1] ? study : levels === models[2] ? study.sensitivity : undefined
      const contribution = level === 2 ? run?.groups.find((g) => g.group === target.id) : undefined
      showSection(target, level, filtered, contribution)
      $('show3d').onclick = () => {
        pause()
        cutaway(...target.center, 'Selected group')
      }
      $('how').onclick = () => info(false)
      document
        .querySelectorAll<HTMLButtonElement>('#scales button')
        .forEach((b, i) => (b.onclick = () => changeLevel(i)))
    } else {
      const profile = trial && ['history', 'depth'].includes(activeMap(trial)) ? undefined : fit
      showEvent(target, level, profile, checked('slab-lines') ? slabs : undefined)
      if (trial) explainOutcome(trial, question, otherMap, target)
      $('event-cut').onclick = () => cutaway(target.lat, target.lon, 'Selected event')
      $('event-section').onclick = () => select(target.branch[level], target.point)
    }
  }
  function select(item?: Feature | Quake, point?: XYZ) {
    interrupt()
    focus = point ?? item?.point
    layers.selected = item
    if (trial && location.hash.startsWith('#backtest')) {
      history.replaceState(null, '', trialHash(item))
    }
    if (picked >= 0) {
      picked = -1
      today.mark(-1)
    }
    if (item) {
      pause()
      today.close()
      mobile(false)
      locations(false)
      if (!trial && 'plane' in item && !checked('features') && !checked('intersections')) {
        $<HTMLInputElement>('features').checked = true
        $<HTMLInputElement>('intersections').checked = true
      }
      panel.scrollTop = 0
    }
    detail()
    sync()
  }
  function changeLevel(i: number) {
    level = i
    if (layers.selected && 'plane' in layers.selected && focus) layers.selected = route(focus, levels[0])[level]
    detail()
    sync()
  }
  function dataset(index: number) {
    if (levels !== models[index]) {
      levels = models[index]
      for (const event of events) event.branch = route(event.point, levels[0])
    }
    level = 2
    focus = undefined
    layers.selected = undefined
    $('study').hidden = index === 0
    $<HTMLDetailsElement>('advanced').open = index !== 0
    $('study').firstChild!.textContent = index === 2 ? '2015–20 · 10 km omitted ' : '2015–20 surfaces '
    $<HTMLInputElement>('features').checked = index !== 0
    $<HTMLInputElement>('intersections').checked = index !== 0
    $<HTMLInputElement>('quakes').checked = true
    $('reset').click()
  }
  function showMap(omit: boolean, kamchatka = false) {
    stopTest()
    leaveCut()
    dataset(omit ? 2 : 1)
    const from = $<HTMLInputElement>('from')
    from.value = '108'
    from.dispatchEvent(new Event('input'))
    if (kamchatka) {
      fly(2)
      select(route(xyz(54.45, 161.69), levels[0])[2])
    } else fly(0)
  }
  function tonga() {
    cutaway(regions[1][1], regions[1][2], regions[1][0])
  }
  function info(data: boolean) {
    pause()
    showInfo(model, models[0][2], data, csvUrl)
    if (!data)
      $('tonga').onclick = () => {
        modal.close()
        tonga()
      }
  }
  $('study').onclick = () => {
    dataset(0)
    fly(0)
  }
  $('example').onclick = tonga
  $('explain').onclick = () => info(false)
  const firstResults = () => {
    pause()
    results(study, model, showMap, tonga)
  }
  const { pause, scope, testing, outcomes } = filters(events, (list) => {
    filtered = list
    if (trial) examples()
    if (layers.selected && !('plane' in layers.selected) && !list.includes(layers.selected))
      layers.selected = undefined
    detail()
    sync()
  })
  function collapseTest(open = false) {
    $('test-panel').classList.toggle('open', open)
    $('test-short').setAttribute('aria-expanded', String(open))
  }
  function examples() {
    if (!trial) return
    const { geometry, history } = comparison(trial, question)
    const active = otherMap ? history : geometry
    const hits = filtered.filter((e) => active.layer.outcomes.get(e)).length
    $('hit-total').textContent = count(hits)
    $('miss-total').textContent = count(filtered.length - hits)
    const pick = $<HTMLSelectElement>('test-pick').value
    const list = filtered
      .filter((e) => {
        if (pick === 'gained') return geometry.layer.outcomes.get(e) && !history.layer.outcomes.get(e)
        if (pick === 'lost') return !geometry.layer.outcomes.get(e) && history.layer.outcomes.get(e)
        return active.layer.outcomes.get(e) === (pick === 'inside')
      })
      .sort((a, b) => b.mag - a.mag)
      .slice(0, 5)
    const host = $('test-list')
    host.replaceChildren()
    if (!list.length) host.textContent = 'No matching events in this selection.'
    for (const e of list) {
      const hit = active.layer.outcomes.get(e)
      const button = document.createElement('button')
      button.className = hit ? 'hit' : 'miss'
      const mag = document.createElement('b'),
        name = document.createElement('span'),
        date = document.createElement('small')
      mag.textContent = 'M' + e.mag.toFixed(1)
      name.textContent = e.place
      date.textContent = e.time.slice(0, 10)
      button.title = e.place + ' · ' + (hit ? 'Hit' : 'Miss')
      button.append(mag, name, date)
      button.onclick = () => {
        collapseTest()
        $<HTMLInputElement>(hit ? 'test-hits' : 'test-misses').checked = true
        if (!layers.cut) {
          globe.spin(false)
          setRegion('Selected event')
          globe.go({ lat: e.lat, lon: e.lon, zoom: 2.6 })
        }
        select(e)
      }
      host.append(button)
    }
  }
  function geometryNote() {
    const current = trial && activeMap(trial)
    $('geom-note').textContent =
      current === 'history' || current === 'depth'
        ? 'The blue volume is shown for comparison only. This map uses no depth variation.'
        : layers.cut
          ? 'Drag to tilt the fitted volume. Density alone can’t establish a cause.'
          : current === 'trained' && trial
            ? count(trial.volume.patches.length) +
              ' components learned from ' +
              count(trial.volume.fit.events) +
              ' M4+ earthquake depths.'
            : 'Blue traces fitted concentrations at depth. The cause remains uncertain.'
  }
  function compare(other: boolean, updateURL = true) {
    if (!trial) return
    otherMap = other
    const active = activeMap(trial)
    activateFit(active === 'original' || question === 'first' ? undefined : trial.volume)
    geometryNote()
    const labels = names(trial, question)
    document.querySelectorAll('#test-model button').forEach((b, i) => {
      b.textContent = labels[i]
      b.setAttribute('aria-pressed', String(other === (i === 1)))
    })
    $<HTMLSelectElement>('test-pair').value = question
    report(trial, question, other)
    if (checked('test-changes')) scope(inScope())
    outcomes(trial.maps[active].layer.outcomes)
    if (updateURL && location.hash.startsWith('#backtest'))
      history.replaceState(null, '', trialHash(layers.selected))
  }
  for (const name of ['test-search', 'test-method']) {
    const section = $<HTMLDetailsElement>(name)
    section.ontoggle = () => {
      if (section.open) section.scrollIntoView({ block: 'start' })
    }
  }
  $('test-pair').onchange = () => {
    question = $<HTMLSelectElement>('test-pair').value as Question
    compare(false)
  }
  function stopTest() {
    pending++
    $('test-status').hidden = true
    if (!trial) return
    pause()
    trial = undefined
    layers.selected = undefined
    activateFit()
    geometryNote()
    collapseTest()
    document.body.classList.remove('testing')
    $('backtest').setAttribute('aria-pressed', 'false')
    $('backtest').querySelector('span')!.textContent = '2024–25 test'
    $('test-key').hidden = $('test-layers').hidden = true
    $<HTMLSelectElement>('test-pick').value = 'outside'
    testing(false, inScope())
    globe.resize()
    if (location.hash.startsWith('#backtest'))
      history.replaceState(null, '', location.pathname + location.search)
  }
  let loaded: Promise<Trial> | undefined
  async function startTest() {
    const id = ++pending
    const status = $('test-status')
    status.hidden = false
    status.textContent = 'Loading the 2024–25 forecast…'
    try {
      const result = await (loaded ??= loadTrial(events))
      if (id !== pending || trial) return
      select()
      pause()
      if (!$('study').hidden) dataset(0)
      mobile(false)
      locations(false)
      today.close()
      weekly.close()
      globe.spin(false)
      trial = result
      question = 'history'
      otherMap = false
      searchReport(trial)
      document.body.classList.add('testing')
      $('backtest').setAttribute('aria-pressed', 'true')
      $('backtest').querySelector('span')!.textContent = 'Exit test'
      status.hidden = $('flash').hidden = true
      $('test-key').hidden = $('test-layers').hidden = false
      for (const key of ['test-hits', 'test-misses', 'test-area']) $<HTMLInputElement>(key).checked = true
      $<HTMLInputElement>('test-changes').checked = false
      $('controls').scrollTop = 0
      $('test-panel').scrollTop = 0
      $<HTMLDetailsElement>('test-method').open = $<HTMLDetailsElement>('test-search').open = false
      testing(true, inScope())
      compare(false, false)
      globe.resize()
    } catch (error) {
      console.warn(error)
      loaded = undefined
      if (id === pending) status.textContent = 'Test data unavailable. Press 2024–25 test to retry.'
    }
  }
  $('backtest').onclick = () => {
    if (trial) stopTest()
    else if (location.hash === '#backtest') startTest()
    else location.hash = 'backtest'
  }
  $('test-short').onclick = () => collapseTest(!$('test-panel').classList.contains('open'))
  $('test-pick').onchange = examples
  $('test-changes').onchange = () => {
    pause()
    scope(inScope())
  }
  document
    .querySelectorAll<HTMLButtonElement>('#test-model button')
    .forEach((b, i) => (b.onclick = () => compare(i === 1)))
  for (const key of ['test-hits', 'test-misses', 'test-area']) $(key).onchange = () => select()
  /** Fly to a recent earthquake and send its waves around Earth. */
  function see(e: Live) {
    interrupt()
    if (!checked('live-quakes')) $('live-quakes').click()
    today.close()
    const [x, y, z] = e.point
    globe.spin(false)
    if (layers.cut) cutaway(Math.asin(z) / rad, Math.atan2(y, x) / rad, 'Recent event')
    else
      globe.go({ lat: Math.asin(z) / rad, lon: Math.atan2(y, x) / rad, zoom: Math.max(2.4, globe.view.zoom) })
    globe.ping(e)
  }
  /** Fly to a raised place, or let go of it. */
  function goTo(e: Raised, stay = false) {
    if (layers.selected) select()
    if (!checked('raised')) $('raised').click()
    picked = picked === e.cell && !stay ? -1 : e.cell
    today.mark(picked)
    globe.spin(false)
    if (picked >= 0) {
      const [x, y, z] = e.point
      const lat = Math.asin(z) / rad,
        lon = Math.atan2(y, x) / rad
      if (layers.cut) cutaway(lat, lon, e.name, true)
      else {
        setRegion(e.name)
        globe.go({ lat, lon, zoom: 2.6 })
      }
    }
    sync()
  }
  /** A numbered place was pressed on the globe. */
  function choose(e: Raised) {
    interrupt()
    today.odds()
    goTo(e)
  }
  const today = card({
    pick: see,
    retry: () => {
      ask()
      ahead.update()
    },
    place: (e) => {
      interrupt()
      today.close()
      goTo(e)
    },
  })
  const weekly = notice(({ lat, lon, name }) => {
    interrupt()
    weekly.close()
    if (layers.cut) return cutaway(lat, lon, name)
    globe.spin(false)
    globe.go({ lat, lon, zoom: Math.max(2.4, globe.view.zoom) })
  })
  // One card is open at a time, also for readers who open them with a keyboard.
  $('now-latest').addEventListener('click', weekly.close)
  $('notice-short').addEventListener('click', today.close)
  const announce = flash()
  const ask = watch((news) => {
    recent = news.list
    today.update(news)
    likely = weekly.render()
    sync()
    if (!trial && news.added.length) {
      document.body.classList.remove('shaken')
      void document.body.offsetWidth
      document.body.classList.add('shaken')
      if (checked('live-quakes')) news.added.forEach(globe.ping)
    }
    const big = news.added.reduce<Live | undefined>((a, b) => (a && a.mag >= b.mag ? a : b), undefined)
    if (!trial && big && big.mag >= 4.5) announce(big, see)
    // The forecast reads M5+, so a new one changes the odds at once.
    if (big && big.mag >= 5) ahead.update()
  })

  const ahead = live(
    events,
    recentUrl,
    (next, note, overlay, local) => {
      places = next
      forecast = overlay
      localChance = local
      if (!places.some((e) => e.cell === picked)) picked = -1
      today.mark(picked)
      today.raised(places, note)
      sync()
    },
    highOdds,
  )
  async function highOdds(feed: Source) {
    if (!feed.online) likely = weekly.failed()
    else {
      const record = await get<Past>('notice.json')
      const { spots } = await feed.at(record.days)
      const list = named(spots, record.limit, feed.bunch(record.days), (s) => label(s, feed.known))
      // One place goes by one name on both cards.
      likely = weekly.show(
        list.map((a) => ({ ...a, name: same(a, places)?.name ?? a.name })),
        record,
        feed.now * day,
      )
    }
    sync()
  }

  // Two ways to be shown around: a flight over the raised places, and the week
  // played back. Touching anything else ends them.
  let ending: (() => void) | undefined
  function interrupt() {
    const end = ending
    ending = undefined
    end?.()
  }
  function tour() {
    const stops = [...places]
    let timer = 0
    const button = $('tour')
    const running = (on: boolean) => {
      button.setAttribute('aria-pressed', String(on))
      button.querySelector('span')!.textContent = on ? 'Stop' : 'Fly to each'
    }
    const next = () => {
      const stop = stops.shift()
      if (!stop) {
        interrupt()
        fly(0)
        return
      }
      goTo(stop, true)
      timer = window.setTimeout(next, 5200)
    }
    ending = () => {
      clearTimeout(timer)
      running(false)
    }
    running(true)
    next()
  }
  function rewind() {
    const to = Date.now()
    let told = to - week
    document.body.classList.add('replaying')
    sync()
    const stop = globe.play(
      to - week,
      to,
      30_000,
      (clock) => {
        today.rewind(clock)
        for (const e of recent) if (e.mag >= 5.5 && e.time > told && e.time <= clock) globe.ping(e)
        told = clock
      },
      () => {
        document.body.classList.remove('replaying')
        today.rewind()
        sync()
        if (ending === stop) ending = undefined
      },
    )
    ending = stop
  }
  $('tour').onclick = () => {
    const on = $('tour').getAttribute('aria-pressed') === 'true'
    interrupt()
    today.close()
    if (!on) tour()
  }
  $('replay').onclick = () => {
    const on = $('replay').getAttribute('aria-pressed') === 'true'
    interrupt()
    if (on) return
    pause()
    select()
    if (!checked('live-quakes')) $('live-quakes').click()
    today.close()
    rewind()
  }
  $('globe').addEventListener(
    'pointerdown',
    () => $('tour').getAttribute('aria-pressed') === 'true' && interrupt(),
  )
  $('mobile').onclick = () => {
    locations(false)
    mobile(!$('controls').classList.contains('open'))
  }
  $('close-controls').onclick = () => mobile(false)
  $('jump-filters').onclick = () => {
    $('catalog-filters').scrollIntoView({ block: 'start' })
    $('mag').focus({ preventScroll: true })
  }
  $('region').onclick = () => locations(Boolean($('locations').hidden))
  function fly(index: number) {
    const [name, lat, lon, zoom] = regions[index]
    select()
    mobile(false)
    locations(false)
    if (index && layers.cut) return cutaway(lat, lon, name)
    if (!index) leaveCut()
    setRegion(name)
    globe.spin(false)
    globe.go({ lat, lon, zoom })
  }
  regions.forEach(([name], i) => {
    const b = document.createElement('button')
    b.textContent = name
    b.onclick = () => fly(i)
    b.setAttribute('aria-pressed', String(i === 0))
    $('locations').append(b)
  })
  document.addEventListener('pointerdown', (e) => {
    const target = e.target as Element
    if (!target.closest('#test-panel')) collapseTest()
    if (!target.closest('.location')) locations(false)
    if (!target.closest('.toolbox')) mobile(false)
    if (!target.closest('#now')) today.close()
    if (!target.closest('#notice')) weekly.close()
    if (target === modal) {
      const rect = modal.getBoundingClientRect()
      if (e.clientX < rect.left || e.clientX > rect.right || e.clientY < rect.top || e.clientY > rect.bottom)
        modal.close()
    }
  })
  document.onkeydown = (e) => {
    if (e.key !== 'Escape' || modal.open || notes.open) return
    if (ending) return interrupt()
    if (!$('locations').hidden) locations(false)
    else if ($('controls').classList.contains('open')) mobile(false)
    else if ($('now').classList.contains('open')) today.close()
    else if ($('notice').classList.contains('open')) weekly.close()
    else if ($('test-panel').classList.contains('open')) collapseTest()
    else if (layers.cut && !layers.selected) leaveCut()
    else if (trial && !layers.selected) stopTest()
    else select()
  }
  $('close').onclick = () => select()
  $('dismiss').onclick = () => modal.close()
  $('data').onclick = $('sources').onclick = () => info(true)
  $('center').onclick = $('orient').onclick = () => fly(0)
  $('open-findings').onclick = () => {
    if (location.hash === '#findings') visit()
    else location.hash = 'findings'
  }
  $('in').onclick = () => globe.zoom(1.35)
  $('out').onclick = () => globe.zoom(1 / 1.35)
  if (!document.fullscreenEnabled) $('full').hidden = true
  $('full').onclick = async () => {
    if (document.fullscreenElement) await document.exitFullscreen()
    else await document.documentElement.requestFullscreen()
  }
  for (const key of ['plates', 'features', 'intersections', 'quakes'])
    $(key).onchange = () => {
      if (
        layers.selected &&
        ((!checked('features') && !checked('intersections') && 'plane' in layers.selected) ||
          (key === 'quakes' && !checked(key) && 'mag' in layers.selected))
      )
        select()
      else sync()
    }
  document
    .querySelectorAll<HTMLButtonElement>('#levels button')
    .forEach((b, i) => (b.onclick = () => changeLevel(i)))
  $('section').onclick = () => {
    const p = xyz(globe.view.lat, globe.view.lon)
    select(route(p, levels[0])[level], p)
  }
  const notes = $<HTMLDialogElement>('research-notes')
  let article: Promise<unknown> | undefined
  $('close-findings').onclick = () => notes.close()
  notes.onclose = () => {
    if (location.hash.startsWith('#findings'))
      history.replaceState(null, '', location.pathname + location.search)
  }
  function options() {
    stopTest()
    select()
    weekly.close()
    today.close()
    if (!checked('raised')) $('raised').click()
    mobile(matchMedia('(max-width:760px)').matches)
    $<HTMLDetailsElement>('options').open = true
    $('forecast').scrollIntoView({ block: 'nearest' })
    $('size').focus({ preventScroll: true })
  }
  document.querySelectorAll<HTMLAnchorElement>('a[href="#live"]').forEach(
    (a) =>
      (a.onclick = (event) => {
        event.preventDefault()
        options()
      }),
  )
  async function visit() {
    if (modal.open) modal.close()
    interrupt()
    const [hash, query] = location.hash.split('?')
    const [page, id] = hash.split('/')
    if (page !== '#findings' && notes.open) notes.close()
    if (page === '#backtest') {
      if (!trial) await startTest()
      if (!trial || location.hash !== hash + (query === undefined ? '' : '?' + query)) return
      const params = new URLSearchParams(query)
      const pairing = params.get('compare')
      question = pairing === 'depth' || pairing === 'original' || pairing === 'first' ? pairing : 'history'
      compare(params.get('map') === 'other', false)
      if (id) {
        const e = trial.events.find((q) => q.id === id)
        if (e) {
          leaveCut()
          $<HTMLInputElement>('test-changes').checked = false
          $<HTMLInputElement>('test-hits').checked = $<HTMLInputElement>('test-misses').checked = true
          scope(trial.events)
          $('reset').click()
          setRegion('Selected event')
          globe.go({ lat: e.lat, lon: e.lon, zoom: 2.6 })
          select(e)
        }
      } else if (params.get('cut') === 'tonga') {
        tonga()
      } else if (layers.selected || layers.cut) {
        leaveCut()
        select()
      }
      return
    }
    if (!page || page === '#antarctica') stopTest()
    if (page === '#tonga') tonga()
    if (!page && location.href.endsWith('#')) {
      $<HTMLDetailsElement>('advanced').open = true
      mobile(matchMedia('(max-width:760px)').matches)
      $('advanced').scrollIntoView({ block: 'nearest' })
    }
    if (page === '#kamchatka') showMap(false, true)
    if (page === '#results') firstResults()
    if (page === '#model') info(false)
    if (page === '#data') info(true)
    if (page === '#live') options()
    if (page === '#antarctica') {
      leaveCut()
      fly(regions.length - 1)
      if (!checked('stations')) $('stations').click()
    }
    if (page === '#lab') {
      const region = regions.find(([name]) => name.toLowerCase().startsWith(id || 'tonga')) ?? regions[1]
      const params = new URLSearchParams(query)
      if (params.get('slab') === '1' && !checked('slab-lines')) $('slab-lines').click()
      cutaway(region[1], region[2], region[0])
    }
    if (page === '#findings') {
      pause()
      const host = $('findings')
      if (!notes.open) notes.showModal()
      if (!article) {
        host.textContent = 'Loading findings…'
        article = import('./findings.ts').then((m) => m.findings(host, model, study))
      }
      try {
        await article
        if (location.hash.split('?')[0] !== hash) return
        const target = id && document.getElementById('finding-' + id)
        if (target) target.scrollIntoView()
        else host.scrollTop = 0
      } catch (error) {
        article = undefined
        host.textContent = 'Could not load findings. Close and reopen to retry.'
        console.warn(error)
      }
    }
  }
  window.addEventListener('hashchange', visit)
  if (!location.hash) globe.arrive()
  visit()
}
main().catch((e) => {
  $('loading').hidden = false
  $('loading').textContent = 'Unable to load the atlas. Reload to retry.'
  console.error(e)
})
