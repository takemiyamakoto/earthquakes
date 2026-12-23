import './style.css'
import {
  createIcons,
  ChartNoAxesCombined,
  Earth,
  Boxes,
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
  Snowflake,
  Scan,
  RadioTower,
  Waves,
  Activity,
  Rotate3d,
  SunMoon,
} from 'lucide'
import csvUrl from '../data/catalog.csv?url'
import recentUrl from '../data/confirm-2026.csv?url'
import {
  parseCatalog,
  prepare,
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
import './lab.css'
// Loaded early because the globe measures the forecast panel on phones.
import './live.css'
import './now.css'
import './notice.css'
import { volume } from './volume.ts'
import { filters } from './filters.ts'
import { showInfo, showEvent, showSection } from './sections.ts'
import { fill, fills, slabContours, stations, type Fill, type Overlay } from './overlays.ts'
import type { Scene } from './live.ts'
import type { Live } from './pulses.ts'
import { card } from './now.ts'
import { watch } from './realtime.ts'
import { notice, outlines } from './notice.ts'

createIcons({
  icons: {
    ChartNoAxesCombined,
    Earth,
    Boxes,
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
    Snowflake,
    Scan,
    RadioTower,
    Waves,
    Activity,
    Rotate3d,
    SunMoon,
  },
})
// Views other than the globe load their code and data on first visit.
type View = 'live' | 'lab' | 'antarctica' | 'findings'
const tabs: Record<View, string> = { live: 'open-live', lab: 'open-lab', antarctica: 'open-antarctica', findings: 'open-findings' }
const asked = () => {
  const name = location.hash.slice(1).split(/[/?]/)[0]
  return Object.hasOwn(tabs, name) ? (name as View) : undefined
}
// A direct link shows its own view while the catalog loads.
const early = asked()
if (early) {
  $(early).hidden = false
  // The forecast shares the globe, which already says that it is loading.
  if (early === 'live') document.body.classList.add('live')
  else $(early).innerHTML = '<p class="wait" role="status">Loading…</p>'
  $('home').removeAttribute('aria-current')
  $(tabs[early]).setAttribute('aria-current', 'page')
}
const regions: [string, number, number, number][] = [
  ['Global view', initial.lat, initial.lon, initial.zoom],
  ['Tonga & Kermadec', -23, -176, 4],
  ['Kamchatka', 54.45, 161.69, 5],
  ['Japan', 38, 141, 4.8],
  ['Indonesia', -4, 120, 2.6],
  ['Philippines', 10, 124, 4.2],
  ['New Zealand', -39, 174, 4.6],
  ['Andes', -22, -70, 2.55],
  ['Alaska & Aleutians', 55, -162, 2.9],
  ['California', 36, -120, 5],
  ['Mediterranean', 38, 23, 2.8],
  ['Mid-Atlantic Ridge', 11, -35, 1.65],
]
/** Slide the underline to the current tab. */
function indicate() {
  const nav = document.querySelector('nav')!
  const tab = nav.querySelector<HTMLElement>('[aria-current]')
  if (!tab) return
  nav.style.setProperty('--at', tab.offsetLeft + 'px')
  nav.style.setProperty('--wide', String(tab.offsetWidth))
}
new ResizeObserver(indicate).observe(document.querySelector('nav')!)
const checked = (key: string) => $<HTMLInputElement>(key).checked
async function main() {
  const [csv, model, early, study]: [
    string,
    Model,
    { nodes: Feature[]; nodes_no_ten: Feature[] },
    Study,
  ] = await Promise.all([
    fetch(csvUrl).then((r) => r.text()),
    fetch('./data/model.json').then((r) => r.json()),
    fetch('./data/early.json').then((r) => r.json()),
    fetch('./data/occurrence.json').then((r) => r.json()),
  ])
  const models = [model.nodes, early.nodes, early.nodes_no_ten].map((nodes) => prepare(nodes))
  let levels = models[0]
  const events = parseCatalog(csv, model.nodes)
  if (events.length !== model.train + model.test)
    throw new Error('Inconsistent catalog and fitted model')
  const layers: MapLayers = { events: [], plates: true, features: [], bend: false, intersections: false }
  const globe = await makeGlobe(layers, events, select)
  $('loading').hidden = true
  document.body.classList.add('ready')
  $('daylight-row').hidden = !globe.gpu
  let filtered = events
  let filling = 0
  let recent: Live[] = []
  let level = 2,
    focus: XYZ | undefined
  // While the forecast is open it owns the globe's layers.
  let scene: Scene | undefined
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
    if (scene) {
      Object.assign(layers, { events: [], features: [], bend: false, intersections: false, glass: false, plates: true, live: undefined, daylight: false, selected: undefined })
      Object.assign(layers, scene)
      globe.draw()
      return
    }
    layers.plates = checked('plates')
    layers.events = checked('quakes') ? filtered : []
    layers.live = checked('live-quakes') ? recent : []
    layers.daylight = checked('daylight')
    layers.bend = checked('features')
    layers.intersections = checked('intersections')
    layers.features = layers.bend || layers.intersections ? levels[level] : []
    $('heat-key').hidden = !layers.bend
    $('example').hidden = layers.features.length > 0
    $('level-controls').hidden = !layers.features.length
    document
      .querySelectorAll('#levels button')
      .forEach((b, i) => b.setAttribute('aria-pressed', String(i === level)))
    layers.glass = checked('glass-earth')
    shade()
    globe.draw()
  }
  // Colored cells load on demand. A later choice wins if loads overlap.
  async function shade() {
    const kind = $<HTMLSelectElement>('fill').value as Fill | ''
    const turn = ++filling
    $('fill-key').hidden = !kind
    if (!kind) {
      layers.fill = undefined
      return
    }
    const { overlay, top } = await fill(kind, filtered)
    if (turn !== filling || scene) return
    const { ends, about } = fills[kind]
    $('fill-key').innerHTML = `<div></div><span>${ends[0]}</span><span>${top || ends[1]}</span><p>${about}</p>`
    layers.fill = overlay
    globe.draw()
  }
  const marks: Partial<Record<string, Overlay>> = {}
  async function mark(id: string, make: () => Promise<Overlay>) {
    if (checked(id)) marks[id] ??= await make()
    remark()
  }
  function remark() {
    if (scene) return
    layers.marks = ['slab-lines', 'stations'].flatMap((key) => (checked(key) && marks[key] ? [marks[key]!] : []))
    if (marks.notice) layers.marks.push(marks.notice)
    globe.draw()
  }
  $('stations').onchange = () => mark('stations', stations)
  $('slab-lines').onchange = () => mark('slab-lines', slabContours)
  $('glass-earth').onchange = $('fill').onchange = $('live-quakes').onchange = $('daylight').onchange = () => sync()
  function detail() {
    const target = layers.selected
    panel.hidden = !target
    document.querySelector<HTMLElement>('.side')!.hidden = Boolean(target)
    if (!target) return
    if ('plane' in target) {
      const run = levels === models[1] ? study : levels === models[2] ? study.sensitivity : undefined
      const contribution = level === 2 ? run?.groups.find((g) => g.group === target.id) : undefined
      showSection(target, level, filtered, contribution)
      $('show3d').onclick = () => {
        pause()
        volume(target, level, filtered)
      }
      $('how').onclick = () => info(false)
      document
        .querySelectorAll<HTMLButtonElement>('#scales button')
        .forEach((b, i) => (b.onclick = () => changeLevel(i)))
    } else {
      showEvent(target, level)
      $('event-section').onclick = () => select(target.branch[level], target.point)
    }
  }
  function select(item?: Feature | Quake, point?: XYZ) {
    focus = point ?? item?.point
    layers.selected = item
    if (item) {
      pause()
      today.close()
      mobile(false)
      locations(false)
      if ('plane' in item && !checked('features') && !checked('intersections')) {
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
    $('study').firstChild!.textContent = index === 2 ? '2015–20 · 10 km omitted ' : '2015–20 surfaces '
    $<HTMLInputElement>('features').checked = true
    $<HTMLInputElement>('intersections').checked = true
    $<HTMLInputElement>('quakes').checked = true
    $('reset').click()
  }
  function showMap(omit: boolean, kamchatka = false) {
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
    dataset(0)
    fly(1)
    select(route(xyz(-18.76, -175.39), levels[0])[2])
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
  $('example').onclick = () => {
    tonga()
    $('show3d').click()
  }
  const firstResults = () => {
    pause()
    results(study, model, showMap, tonga)
  }
  const pause = filters(events, (list) => {
    filtered = list
    if (layers.selected && !('plane' in layers.selected) && !list.includes(layers.selected))
      layers.selected = undefined
    detail()
    sync()
  })
  const today = card(
    (e) => {
      if (!checked('live-quakes')) $('live-quakes').click()
      today.close()
      const [x, y, z] = e.point
      globe.spin(false)
      globe.go({ lat: Math.asin(z) / rad, lon: Math.atan2(y, x) / rad, zoom: Math.max(2.4, globe.view.zoom) })
      globe.ping(e)
    },
    () => ask(),
  )
  const full = (path: string) => new URL(path, document.baseURI).href
  const odds = notice(
    { data: full('./data/'), catalog: full(csvUrl), recent: full(recentUrl) },
    ({ lat, lon }) => {
      odds.close()
      globe.spin(false)
      globe.go({ lat, lon, zoom: Math.max(2.4, globe.view.zoom) })
    },
    (list) => {
      marks.notice = list.length ? outlines(list) : undefined
      remark()
    },
  )
  const ask = watch((news) => {
    recent = news.list
    today.update(news)
    // Other views cover the notice, so its odds can wait.
    if (!asked()) odds.check(news)
    if (scene) return
    sync()
    if (checked('live-quakes')) news.added.forEach(globe.ping)
  })
  $('mobile').onclick = () => {
    locations(false)
    mobile(!$('controls').classList.contains('open'))
  }
  $('close-controls').onclick = () => mobile(false)
  $('region').onclick = () => locations(Boolean($('locations').hidden))
  function fly(index: number) {
    const [name, lat, lon, zoom] = regions[index]
    $('region').querySelector('span')!.textContent = name
    document
      .querySelectorAll('#locations button')
      .forEach((b, i) => b.setAttribute('aria-pressed', String(i === index)))
    select()
    mobile(false)
    locations(false)
    if (index) globe.spin(false)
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
    if (!target.closest('.location')) locations(false)
    if (!target.closest('.toolbox')) mobile(false)
    if (!target.closest('#now')) today.close()
    if (!target.closest('#notice')) odds.close()
    if (target === modal) {
      const rect = modal.getBoundingClientRect()
      if (
        e.clientX < rect.left ||
        e.clientX > rect.right ||
        e.clientY < rect.top ||
        e.clientY > rect.bottom
      )
        modal.close()
    }
  })
  document.onkeydown = (e) => {
    if (e.key !== 'Escape' || modal.open) return
    if (!$('locations').hidden) locations(false)
    else if ($('controls').classList.contains('open')) mobile(false)
    else if ($('now').classList.contains('open')) today.close()
    else if ($('notice').classList.contains('open')) odds.close()
    else select()
  }
  $('close').onclick = () => select()
  $('dismiss').onclick = () => modal.close()
  $('data').onclick = $('sources').onclick = () => info(true)
  $('center').onclick = $('orient').onclick = () => fly(0)
  const open = (hash: string) => () => (location.hash = hash)
  $('home').onclick = () => {
    if (location.hash) history.pushState(null, '', location.pathname + location.search)
    visit()
    fly(0)
  }
  $('open-live').onclick = open('live')
  $('open-lab').onclick = open('lab/tonga')
  $('open-antarctica').onclick = open('antarctica')
  $('open-findings').onclick = open('findings')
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
    // Enter on the globe lands here too, and the forecast has no sections.
    if (scene) return
    const p = xyz(globe.view.lat, globe.view.lon)
    select(route(p, levels[0])[level], p)
  }
  const views: Partial<Record<View, Promise<{ start?: () => void; stop?: () => void }>>> = {}
  function release() {
    if (document.body.classList.contains('live')) {
      document.body.classList.remove('live')
      globe.resize()
    }
    if (!scene) return
    scene = undefined
    layers.marks = []
    sync()
    mark('stations', stations)
    mark('slab-lines', slabContours)
  }
  async function visit() {
    if (modal.open) modal.close()
    const active = asked()
    for (const key of Object.keys(tabs) as View[]) {
      const on = key === active
      if (!on && !$(key).hidden) views[key]?.then((v) => v.stop?.())
      $(key).hidden = !on
      if (on) $(tabs[key]).setAttribute('aria-current', 'page')
      else $(tabs[key]).removeAttribute('aria-current')
    }
    if (active) $('home').removeAttribute('aria-current')
    else $('home').setAttribute('aria-current', 'page')
    if (active !== 'live') release()
    // Other views cover the globe, so it can stop drawing.
    globe.rest(Boolean(active) && active !== 'live')
    indicate()
    if (!active) {
      if (location.hash === '#tonga') $('example').click()
      if (location.hash === '#kamchatka') showMap(false, true)
      if (location.hash === '#results') firstResults()
      if (location.hash === '#model') info(false)
      if (location.hash === '#data') info(true)
      return
    }
    pause()
    const host = $(active)
    try {
      if (active === 'live') {
        select()
        globe.spin(false)
        document.body.classList.add('live')
        globe.resize()
        scene ??= { marks: [] }
        sync()
        if (views.live) (await views.live).start?.()
        else {
          host.innerHTML = '<p class="wait" role="status">Loading the forecast…</p>'
          const stage = {
            go: globe.go,
            show(next: Scene) {
              if (!scene) return
              scene = { fill: undefined, ...next }
              sync()
            },
          }
          views.live = import('./live.ts').then((m) => m.live(host, events, recentUrl, stage))
          await views.live
        }
      } else if (active === 'lab') {
        const { lab, parse } = await import('./lab.ts')
        const state = parse(location.hash) ?? parse('#lab')!
        const known = views.lab as ReturnType<typeof lab> | undefined
        if (known) (await known).show(state)
        else {
          host.innerHTML = '<p class="wait" role="status">Loading sections…</p>'
          views.lab = lab(host, events, models[0][2], state, (hash) => history.replaceState(null, '', hash))
          await views.lab
        }
      } else if (active === 'antarctica') {
        if (!views.antarctica) {
          host.innerHTML = '<p class="wait" role="status">Loading Antarctica…</p>'
          views.antarctica = import('./antarctica.ts').then((m) => m.antarctica(host))
        }
        await views.antarctica
      } else {
        if (!views.findings) {
          host.innerHTML = '<p class="wait" role="status">Loading findings…</p>'
          views.findings = import('./findings.ts').then((m) => m.findings(host, model, study))
        }
        await views.findings
        const id = location.hash.split('/')[1]
        const target = id ? document.getElementById('finding-' + id) : null
        if (target) target.scrollIntoView()
        else host.scrollTop = 0
      }
    } catch (error) {
      delete views[active]
      host.innerHTML = '<p class="wait" role="alert">This view could not load. Reload to try again.</p>'
      console.error(error)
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
