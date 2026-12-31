import './style.css'
import {
  createIcons,
  ChartNoAxesCombined,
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
  Move,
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
  formatCoordinate,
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
import './mixture.css'
import { dailyPanel, type DailyPanel } from './learning-panel.ts'
import { inKamchatka } from './trust.ts'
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
import { closeZoom, type Fit, type Surface } from './subsurface.ts'
import type { Shown } from './shells.ts'
import { levels as shellLevels, type Voxels } from './voxels.ts'
import { slabMesh, type SlabData, type SlabMesh } from './slabs.ts'
import type { Source } from './source.ts'
import { filters } from './filters.ts'
import { showInfo, showEvent, showSection } from './sections.ts'
import { fill, fills, get, stations, type Fill, type Overlay } from './overlays.ts'
import type { Live } from './pulses.ts'
import { card, flash, week, type Place } from './now.ts'
import { watch } from './realtime.ts'
import { displayPlace } from './place.ts'
import { circle, label } from './ahead.ts'
import { day } from './feed.ts'
import { named, notice, outlines, type Named, type Past } from './notice.ts'
import type { Raised } from './signals.ts'

createIcons({
  icons: {
    ChartNoAxesCombined,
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
    Move,
    Rotate3d,
    SunMoon,
    History,
    Plane,
  },
})
/** Close enough to tilt the globe and trace the fitted volume. */
const inside = 6.5
const regions: [string, number, number, number][] = [
  ['Global view', initial.lat, initial.lon, initial.zoom],
  ['Tonga & Kermadec', -20.5, -178.2, inside],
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
  for (const event of events) event.place = displayPlace(event.place)
  if (events.length !== model.train + model.test) throw new Error('Inconsistent catalog and fitted model')
  const layers: MapLayers = { events: [], plates: true, features: [], bend: false, intersections: false }
  const globe = await makeGlobe(layers, events, select, choose)
  $('loading').hidden = true
  document.body.classList.add('ready')
  $('daylight-row').hidden = !globe.gpu
  let trial: Trial | undefined
  let daily: DailyPanel | undefined
  let otherMap = false
  let question: Question = 'stable'
  let localSequence = false
  function activeMap(t: Trial) {
    const pair = t.pairs[question]
    return otherMap ? pair.right : pair.left
  }
  const nearTonga = (lat: number, lon: number) =>
    Math.abs(lat - regions[1][1]) < 0.01 && Math.abs(lon - regions[1][2]) < 0.01
  function trialHash(
    item?: Feature | Quake,
    atTonga = globe.view.zoom >= closeZoom && nearTonga(globe.view.lat, globe.view.lon),
  ) {
    if (daily) return daily.hash()
    const suffix = item && 'mag' in item ? '/' + encodeURIComponent(item.id) : ''
    const params = new URLSearchParams()
    if (question !== 'stable' || checked('test-weight')) params.set('compare', question)
    if (localSequence) params.set('case', 'kamchatka')
    if (checked('test-weight')) params.set('weight', 'on')
    if (otherMap) params.set('map', 'other')
    if (!item && atTonga) params.set('cut', 'tonga')
    return '#backtest' + suffix + (params.size ? '?' + params : '')
  }
  let pending = 0
  function inScope() {
    let list = trial?.events ?? events
    if (localSequence && trial) list = list.filter(inKamchatka)
    if (trial && checked('test-changes')) {
      const { geometry, history } = comparison(trial, question)
      list = list.filter((e) => geometry.layer.outcomes.get(e) !== history.layer.outcomes.get(e))
    }
    return list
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
  let zoomed = false
  let tracing: XYZ | undefined
  const surfaceStatus = $('surface-status')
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
    // Each worker caches one grid. Never reuse it across different fits.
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
        }: MessageEvent<{ cloud: Float32Array } | { id: number; surface: Surface } | { id: number; volume: Voxels }>) => {
          if (worker !== builder) return
          if ('cloud' in data) layers.cloud = data.cloud
          else if (data.id === generation && tracing) {
            if ('volume' in data) layers.volume = { ...data.volume, center: tracing }
            else layers.surface = { ...data.surface, center: tracing }
            tracing = undefined
          } else return
          globe.draw()
        }
        worker.onerror = () => {
          if (worker !== builder) return
          worker.terminate()
          builder = undefined
          $('learning').textContent = surfaceStatus.textContent = 'Could not draw the learned volume.'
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
    invalidateSurface()
    if (layers.selected) detail()
  }
  function invalidateSurface() {
    generation++
    tracing = undefined
    layers.surface = layers.volume = undefined
    surfaceStatus.textContent = ''
    globe.draw()
  }
  $('shell').onchange = () => {
    const value = $<HTMLSelectElement>('shell').value
    layers.shown = value === 'all' ? 'all' : (+value as Shown)
    // The GPU holds every level at once. A mesh has to be traced again.
    if (globe.solid) globe.adjust()
    else invalidateSurface()
  }
  $('cut').oninput = () => {
    layers.cut = +$<HTMLInputElement>('cut').value / 100
    $('cut-value').textContent = layers.cut ? $<HTMLInputElement>('cut').value + '%' : 'Off'
    $('cut-key').hidden = !layers.cut
    globe.adjust()
  }
  if (!globe.solid) {
    // A mesh traces one level at a time and can't be cut open.
    $('cut').closest('label')!.hidden = true
    $<HTMLSelectElement>('shell').options[0].remove()
    $<HTMLSelectElement>('shell').value = '1'
  }
  /** The density of the shell that a mesh traces, or the lowest one shown. */
  const shownLevel = () => {
    const value = $<HTMLSelectElement>('shell').value
    return value === 'all' ? 0 : +value
  }
  let destination = { name: regions[0][0], point: xyz(initial.lat, initial.lon) }
  layers.onView = ({ lat, lon, zoom }, moving) => {
    const close = zoom >= closeZoom && !!layers.learned
    if (!moving) {
      // A free zoom can end far from the last named destination. On phones
      // this label is also the only visible readout of the map center.
      const here = dot(destination.point, xyz(lat, lon)) > Math.cos(100 / R)
      const named = here && destination.name !== regions[0][0] && destination.name !== 'Map center'
      showRegion(zoom <= 1.1 ? regions[0][0] : named ? destination.name : formatCoordinate(lat, lon))
    }
    if (close !== zoomed) {
      zoomed = close
      $('dive').hidden = close
      $('depth-info').hidden = $('density-controls').hidden = !close
      document.body.classList.toggle('zoomed', close)
      const about = close ? 'Reset tilt and turn' : 'Return to global view'
      $('orient').title = about
      $('orient').setAttribute('aria-label', about)
      geometryNote()
    }
    if (!close) return
    $('center-odds').textContent = !moving && layers.forecast && localChance ? localChance(lat, lon) : ''
    if (moving) {
      surfaceStatus.textContent = ''
      return
    }
    // The mesh lives in Earth coordinates. Keep it through small pans,
    // changes of angle and zoom. Only sample again when the globe rests.
    const center = xyz(lat, lon)
    const shape = layers.volume ?? layers.surface
    if (shape && dot(shape.center, center) > Math.cos(100 / R)) {
      const some = 'peak' in shape ? shape.peak > Math.log10(shellLevels[shownLevel()]) : shape.triangles.length
      surfaceStatus.textContent = some ? '' : 'No fitted surface nearby at this density.'
      return
    }
    if (!builder) {
      surfaceStatus.textContent = $('learning').textContent
      return
    }
    // One grid at a time. Its reply redraws the globe, so a rapid series
    // of pans requests only the latest center after the worker finishes.
    surfaceStatus.textContent = 'Tracing the fitted surface…'
    if (tracing) return
    tracing = center
    builder.postMessage({ id: ++generation, lat, lon, level: globe.solid ? undefined : shellLevels[shownLevel()] })
  }
  function setRegion(name: string, lat: number, lon: number) {
    destination = { name, point: xyz(lat, lon) }
    showRegion(name)
  }
  function showRegion(name: string) {
    const label = $('region').querySelector('span')!
    if (label.textContent === name) return
    label.textContent = name
    document
      .querySelectorAll('#locations button')
      .forEach((b) => b.setAttribute('aria-pressed', String(b.textContent === name)))
  }
  function zoomToDepth(lat: number, lon: number, title: string, keepSelection = false, depth?: number) {
    $<HTMLInputElement>('learned').checked = true
    if (keepSelection) {
      // Fold the inspector where it would cover the map, keeping the ring,
      // depth connector and the replay link attached to the selected event.
      panel.classList.add('compact')
      sync()
    } else select()
    mobile(false)
    locations(false)
    $('controls').scrollTop = 0
    setRegion(title, lat, lon)
    globe.spin(false)
    globe.focusDepth({ lat, lon, depth, zoom: keepSelection ? Math.max(inside, globe.view.zoom) : inside })
    if (trial && location.hash.startsWith('#backtest'))
      history.replaceState(null, '', trialHash(layers.selected, nearTonga(lat, lon)))
  }
  $('example').onclick = () => {
    const { lat, lon } = globe.view
    const target = layers.selected
    if (target && 'mag' in target) zoomToDepth(target.lat, target.lon, 'Selected event', true, target.depth)
    else if (target) zoomToDepth(...target.center, 'Selected group', true)
    else zoomToDepth(lat, lon, 'Map center')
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
    layers.comparison = checked('slab-lines') ? slabs : undefined
    layers.learned = checked('learned')
    $('structure').classList.toggle('muted', !layers.learned)
    layers.plates = checked('plates')
    if (daily) {
      layers.backtest = daily.layer()
      layers.events = []
    } else if (trial) {
      const active = trial.maps[activeMap(trial)].layer
      const mixture = activeMap(trial) === 'mixture'
      const weights = (mixture || activeMap(trial) === 'adaptive') && checked('test-weight')
      $('weight-key').hidden = $('mini-weight').hidden = !weights
      $('area-key').hidden = weights
      layers.backtest = weights
        ? { ...active, overlay: mixture ? trial.mix.overlay : trial.trust.overlay }
        : checked('test-area')
          ? active
          : { ...active, overlay: () => {} }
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
    $('fill-key').innerHTML =
      `<div></div><span>${ends[0]}</span><span>${top || ends[1]}</span><p>${about}</p>`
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
    if (daily) layers.marks.push(daily.marks)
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
    const summary = 'plane' in target ? 'Group ' + target.id : `M${target.mag.toFixed(1)} · ${target.depth} km`
    $('inspect-summary').querySelector('span')!.textContent = summary
    $('inspect-summary').setAttribute('aria-label', 'Show details for ' + summary)
    if ('plane' in target) {
      const run = levels === models[1] ? study : levels === models[2] ? study.sensitivity : undefined
      const contribution = level === 2 ? run?.groups.find((g) => g.group === target.id) : undefined
      showSection(target, level, filtered, contribution)
      $('show3d').onclick = () => {
        pause()
        zoomToDepth(...target.center, 'Selected group', true)
      }
      $('how').onclick = () => info(false)
      document
        .querySelectorAll<HTMLButtonElement>('#scales button')
        .forEach((b, i) => (b.onclick = () => changeLevel(i)))
    } else {
      const profile =
        trial && ['history', 'depth', 'fixed', 'level'].includes(activeMap(trial)) ? undefined : fit
      const weighted = !!trial && (fit === trial.directVolume || fit === trial.initialVolume)
      showEvent(target, level, profile, checked('slab-lines') ? slabs : undefined, weighted)
      if (trial) explainOutcome(trial, question, otherMap, target)
      $('event-zoom').onclick = () => zoomToDepth(target.lat, target.lon, 'Selected event', true, target.depth)
      $('event-section').onclick = () => select(target.branch[level], target.point)
    }
  }
  function select(item?: Feature | Quake, point?: XYZ) {
    interrupt()
    panel.classList.remove('compact')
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
    if (layers.selected && 'plane' in layers.selected && focus)
      layers.selected = route(focus, levels[0])[level]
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
    dataset(omit ? 2 : 1)
    const from = $<HTMLInputElement>('from')
    from.value = '108'
    from.dispatchEvent(new Event('input'))
    if (kamchatka) {
      fly(2)
      select(route(xyz(54.45, 161.69), levels[0])[2])
    } else fly(0)
  }
  /** The showcase is a place on this globe. Every way to it lands on the same view. */
  function tonga() {
    setSequence(false)
    zoomToDepth(regions[1][1], regions[1][2], regions[1][0])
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
  $('tonga-zoom').onclick = tonga
  $('explain').onclick = () => info(false)
  const firstResults = () => {
    pause()
    results(study, model, showMap, tonga)
  }
  const { pause, scope, testing, outcomes } = filters(events, (list) => {
    filtered = list
    if (trial && !daily) examples()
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
    $('hit-word').textContent = hits === 1 ? 'hit' : 'hits'
    $('miss-word').textContent = filtered.length - hits === 1 ? 'miss' : 'misses'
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
        globe.spin(false)
        setRegion('Selected event', e.lat, e.lon)
        globe.go({ lat: e.lat, lon: e.lon, depth: e.depth, zoom: Math.max(globe.view.zoom, localSequence ? 9 : 2.6) })
        select(e)
      }
      host.append(button)
    }
  }
  function geometryNote() {
    const current = trial && activeMap(trial)
    const learned = trial && (daily || fit === trial.directVolume || fit === trial.initialVolume)
    $('density-controls').querySelector('p')!.textContent = learned
      ? 'Relative density scaled to the training count, per million km³. Depth is true to scale.'
      : 'Fitted events per million km³ over the training period. Depth is true to scale.'
    if (daily) {
      $('geom-note').textContent = daily.geometryNote()
      return
    }
    $('geom-note').textContent =
      current === 'stable'
        ? 'Blue shows the learned 3D volume. Makoto compares depth and spread at two scales. Select an event to inspect its rank.'
        : current === 'stablePlain' || current === 'stableMuted'
          ? 'Blue shows the learned 3D fit used by Combined. This control omits the new geometry terms.'
          : current === 'transportMuted'
            ? 'Blue shows the earlier Direct 3D fit. The directional terms in Residual 3D are off.'
            : current === 'residual'
              ? 'Blue shows the learned 3D volume. Makoto also uses the initial sheet shapes. Select an event to see how geometry changed its cell.'
              : current === 'muted' || current === 'residualPlain'
                ? 'Blue shows the learned 3D volume used by Combined. The new correction uses activity and depth summaries only.'
                : current === 'frontier'
                  ? 'Blue shows the 3D fit used to model active months and repeats. Select an event to see its cell’s rank.'
                  : current === 'incremental' || current === 'starting'
                    ? 'Blue shows the learned 3D fit. Incremental depth uses changes from the 30 km fit to refine its ranking.'
                    : current === 'mixture'
                      ? 'Blue shows the Density 3D fit. Select an event to see how Makoto weighted all three maps.'
                      : current === 'stats' || current === 'without' || current === 'plain'
                        ? 'Blue shows the fitted volume for comparison. This map uses depth statistics alone with activity.'
                        : current === 'density'
                          ? 'Blue shows the fitted volume. Makoto combines its shape with recurring activity and local depths.'
                          : current === 'stableFixed' ||
                              current === 'residualFixed' ||
                              current === 'flatFrontier' ||
                              current === 'matched' ||
                              current === 'activity' ||
                              current === 'constant' ||
                              current === 'history' ||
                              current === 'depth' ||
                              current === 'fixed' ||
                              current === 'level'
                            ? 'Blue shows the 3D fit for comparison. This map uses no measured depth variation.'
                            : current === 'adaptive'
                              ? 'Blue shows the 3D fit. Geometry weight controls how much it changes each cell’s forecast.'
                              : current === 'direct' && trial
                                ? count(trial.directModel.components) +
                                  ' curved components reshaped by forecast errors. Physical causes remain uncertain.'
                                : current === 'initial'
                                  ? 'Initial shapes with the same learned weights as Direct 3D.'
                                  : current === 'trained' && trial
                                    ? count(trial.volume.patches.length) +
                                      ' components learned from ' +
                                      count(trial.volume.fit.events) +
                                      ' M4+ earthquake depths.'
                                    : zoomed
                                      ? 'Blue shows fitted density. It can’t establish a cause.'
                                      : 'Zoom in to see the blue fit at depth. It can’t establish a cause.'
  }
  function compare(other: boolean, updateURL = true) {
    if (!trial) return
    otherMap = other
    const active = activeMap(trial)
    const blend = active === 'mixture'
    const weightLayer = blend || active === 'adaptive'
    $('test-weight-row').hidden = !weightLayer
    $('weight-label').textContent = blend ? 'Largest weight' : 'Geometry weight'
    $('mini-weight-label').textContent = blend ? 'Largest weight' : '3D weight'
    $('mix-colors').hidden = !blend
    $('trust-colors').hidden = blend
    if (!weightLayer && checked('test-weight')) showWeights(false)
    const next =
      active === 'original' || question === 'first'
        ? undefined
        : active === 'initial'
          ? trial.initialVolume
          : active === 'trained' || trial.pairs[question].left === 'trained'
            ? trial.volume
            : trial.directVolume
    activateFit(next)
    searchReport(trial, question, other)
    geometryNote()
    const labels = names(trial, question)
    document.querySelectorAll('#test-model button').forEach((b, i) => {
      b.textContent = labels[i]
      b.setAttribute('aria-pressed', String(other === (i === 1)))
    })
    $<HTMLSelectElement>('test-pair').value = question
    report(trial, question, other, localSequence)
    if (checked('test-changes')) scope(inScope())
    outcomes(trial.maps[active].layer.outcomes)
    if (updateURL && location.hash.startsWith('#backtest'))
      history.replaceState(null, '', trialHash(layers.selected))
  }
  for (const name of [
    'test-search',
    'test-method',
    'test-kam',
    'test-direction',
    'test-swaps',
    'test-combined',
  ]) {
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
    daily?.stop()
    daily = undefined
    trial = undefined
    setSequence(false)
    layers.selected = undefined
    activateFit()
    geometryNote()
    collapseTest()
    document.body.classList.remove('testing')
    $('backtest').setAttribute('aria-pressed', 'false')
    $('backtest').querySelector('span')!.textContent = 'Forecast lab'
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
    status.textContent = 'Loading the forecast maps…'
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
      question = 'stable'
      otherMap = false
      document.body.classList.add('testing')
      $('backtest').setAttribute('aria-pressed', 'true')
      $('backtest').querySelector('span')!.textContent = 'Exit test'
      status.hidden = $('flash').hidden = true
      $('test-key').hidden = $('test-layers').hidden = false
      showWeights(false)
      for (const key of ['test-hits', 'test-misses', 'test-area']) $<HTMLInputElement>(key).checked = true
      $<HTMLInputElement>('test-changes').checked = false
      $('controls').scrollTop = 0
      $('test-panel').scrollTop = 0
      $<HTMLDetailsElement>('test-amorgos').open =
        $<HTMLDetailsElement>('test-kam').open =
        $<HTMLDetailsElement>('test-method').open =
        $<HTMLDetailsElement>('test-search').open =
          false
      testing(true, inScope())
      compare(false, false)
      globe.resize()
    } catch (error) {
      console.warn(error)
      loaded = undefined
      if (id === pending) status.textContent = 'Test data unavailable. Press Forecast lab to retry.'
    }
  }
  $('backtest').onclick = () => {
    if (trial) stopTest()
    else if (location.hash.startsWith('#backtest')) visit()
    else location.hash = 'backtest?compare=learning'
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
  function showWeights(enabled: boolean) {
    $<HTMLInputElement>('test-weight').checked = enabled
    $<HTMLInputElement>('test-area').checked = !enabled
  }
  $('test-weight').onchange = () => {
    showWeights(checked('test-weight'))
    select()
  }
  $('test-area').onchange = () => {
    if (checked('test-area')) showWeights(false)
    select()
  }
  for (const key of ['test-hits', 'test-misses']) $(key).onchange = () => select()
  function setSequence(active: boolean) {
    if (localSequence === active) return
    localSequence = active
    $('clear-kam').hidden = !active
    if (trial) {
      scope(inScope())
      report(trial, question, otherMap, active)
    }
  }
  $('clear-kam').onclick = () => {
    setSequence(false)
    $<HTMLInputElement>('test-changes').checked = false
    scope(inScope())
    $('reset').click()
    fly(0)
  }
  /** Fly to a recent earthquake and send its waves around Earth. */
  function see(e: Live) {
    interrupt()
    if (!checked('live-quakes')) $('live-quakes').click()
    today.close()
    const [x, y, z] = e.point
    globe.spin(false)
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
      setRegion(e.name, lat, lon)
      globe.go({ lat, lon, zoom: Math.max(2.6, globe.view.zoom) })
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
    setRegion(name, lat, lon)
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
    setSequence(false)
    select()
    mobile(false)
    locations(false)
    setRegion(name, lat, lon)
    globe.spin(false)
    globe.go({ lat, lon, zoom })
  }
  regions.forEach(([name], i) => {
    const b = document.createElement('button')
    b.textContent = name
    b.onclick = () => (i === 1 ? tonga() : fly(i))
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
    else if (trial && !layers.selected) stopTest()
    else select()
  }
  $('inspect-summary').onclick = () => {
    panel.classList.remove('compact')
    panel.scrollTop = 0
    $('close').focus({ preventScroll: true })
  }
  $('close').onclick = () => {
    select()
    $('globe').focus({ preventScroll: true })
  }
  $('dismiss').onclick = () => modal.close()
  $('data').onclick = $('sources').onclick = () => info(true)
  $('center').onclick = () => fly(0)
  $('orient').onclick = () => (zoomed ? globe.level() : fly(0))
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
      daily?.stop()
      daily = undefined
      if (pairing === 'learning') {
        pause()
        layers.selected = undefined
        setSequence(false)
        showWeights(false)
        $<HTMLInputElement>('test-changes').checked = false
        question = 'stable'
        compare(false, false)
        daily = dailyPanel(
          trial, events, recentUrl, params, sync,
          (lat, lon, depth) => {
            collapseTest()
            if (depth) return zoomToDepth(lat, lon, 'Forecast geometry')
            setRegion('Daily epicenter', lat, lon)
            globe.spin(false)
            globe.go({ lat, lon, zoom: 4 })
          },
          (volume) => {
            activateFit(volume)
            geometryNote()
          },
        )
        geometryNote()
        detail()
        sync()
        return
      }
      $('test-panel').scrollTop = 0
      question =
        pairing && Object.hasOwn(trial.pairs, pairing)
          ? (pairing as Question)
          : params.get('weight') === 'on'
            ? 'trust'
            : 'stable'
      const studyArea = params.get('case') === 'kamchatka'
      const leaveArea = localSequence && !studyArea
      setSequence(studyArea)
      showWeights(params.get('weight') === 'on')
      compare(params.get('map') === 'other', false)
      if (id) {
        const e = trial.events.find((q) => q.id === id)
        if (e) {
          $<HTMLInputElement>('test-changes').checked = false
          $<HTMLInputElement>('test-hits').checked = $<HTMLInputElement>('test-misses').checked = true
          scope(inScope())
          $('reset').click()
          setRegion('Selected event', e.lat, e.lon)
          globe.go({ lat: e.lat, lon: e.lon, depth: e.depth, zoom: localSequence ? 9 : 2.6 })
          select(e)
        }
      } else if (studyArea) {
        $<HTMLInputElement>('test-changes').checked = false
        $<HTMLInputElement>('test-hits').checked = $<HTMLInputElement>('test-misses').checked = true
        scope(inScope())
        $('reset').click()
        select()
        collapseTest()
        $<HTMLDetailsElement>('test-amorgos').open = $<HTMLDetailsElement>('test-kam').open = false
        $('test-panel').scrollTop = 0
        setRegion('Kamchatka', 51.3, 159.8)
        globe.go({ lat: 51.3, lon: 159.8, zoom: 8 })
      } else if (params.get('cut') === 'tonga') {
        $<HTMLDetailsElement>('test-search').open = false
        $('test-panel').scrollTop = 0
        collapseTest()
        tonga()
      } else if (leaveArea) {
        $('clear-kam').click()
        $<HTMLDetailsElement>('test-amorgos').open = $<HTMLDetailsElement>('test-kam').open = false
        $('test-panel').scrollTop = 0
      } else if (layers.selected) select()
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
      fly(regions.length - 1)
      if (!checked('stations')) $('stations').click()
    }
    if (page === '#lab') {
      const region = regions.find(([name]) => name.toLowerCase().startsWith(id || 'tonga')) ?? regions[1]
      const params = new URLSearchParams(query)
      if (params.get('slab') === '1' && !checked('slab-lines')) $('slab-lines').click()
      zoomToDepth(region[1], region[2], region[0])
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
