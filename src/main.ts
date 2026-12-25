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
  History,
  Plane,
} from 'lucide'
import csvUrl from '../data/catalog.csv?url'
import recentUrl from '../data/confirm-2026.csv?url'
import {
  dot,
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
import './lab.css'
// Loaded early because the globe measures the forecast panel on phones.
import './live.css'
import './now.css'
import './notice.css'
import { volume } from './volume.ts'
import { filters } from './filters.ts'
import { showInfo, showEvent, showSection } from './sections.ts'
import { fill, fills, get, slabContours, stations, type Fill, type Overlay } from './overlays.ts'
import type { Scene } from './live.ts'
import type { Live } from './pulses.ts'
import { card, flash, week, type Place } from './now.ts'
import { watch } from './realtime.ts'
import { around, circle, label, odds, percent } from './ahead.ts'
import { day, type Report } from './feed.ts'
import { cycle } from './motion.ts'
import { named, notice, outlines, type Named, type Past } from './notice.ts'
import { source } from './source.ts'
import type { Raised } from './signals.ts'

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
    History,
    Plane,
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
  const globe = await makeGlobe(layers, events, select, choose)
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
    if (scene) {
      Object.assign(layers, { events: [], features: [], bend: false, intersections: false, glass: false, plates: true, daylight: false, selected: undefined })
      // Smaller ones are listed mainly in the US, and would crowd the shading.
      layers.live = recent.filter((e) => e.mag >= 4.5)
      Object.assign(layers, scene)
      globe.draw()
      return
    }
    layers.plates = checked('plates')
    layers.events = checked('quakes') ? filtered : []
    layers.live = checked('live-quakes') ? recent : []
    layers.raised = checked('raised') ? places : []
    layers.picked = picked
    layers.raisedColor = layers.sparks = undefined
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
    remark()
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
    if (scene) return
    remark()
    globe.draw()
  }
  /** The raised place whose circle holds the center of this one, if any. */
  const same = (a: Named, list: Raised[]) => list.find((b) => dot(xyz(a.lat, a.lon), b.point) > Math.cos(circle / R))
  function remark() {
    layers.marks = ['slab-lines', 'stations'].flatMap((key) => (checked(key) && marks[key] ? [marks[key]!] : []))
    // This week's odds say nothing about a replayed day, and a red circle
    // already marks its place.
    if (document.body.classList.contains('replaying')) return
    const bare = likely.filter((a) => !same(a, layers.raised ?? []))
    if (bare.length) layers.marks.push(outlines(bare))
  }
  $('stations').onchange = () => mark('stations', stations)
  $('slab-lines').onchange = () => mark('slab-lines', slabContours)
  $('glass-earth').onchange = $('fill').onchange = $('live-quakes').onchange = $('raised').onchange = $('daylight').onchange = () => sync()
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
    interrupt()
    focus = point ?? item?.point
    layers.selected = item
    if (picked >= 0) {
      picked = -1
      today.mark(-1)
    }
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
  /** Fly to a recent earthquake and send its waves around Earth. */
  function see(e: Live) {
    interrupt()
    if (!scene && !checked('live-quakes')) $('live-quakes').click()
    today.close()
    const [x, y, z] = e.point
    globe.spin(false)
    globe.go({ lat: Math.asin(z) / rad, lon: Math.atan2(y, x) / rad, zoom: Math.max(2.4, globe.view.zoom) })
    globe.ping(e)
  }
  /** Fly to a raised place, or let go of it. */
  function goTo(e: Raised, stay = false) {
    if (!checked('raised')) $('raised').click()
    picked = picked === e.cell && !stay ? -1 : e.cell
    today.mark(picked)
    globe.spin(false)
    if (picked >= 0) {
      const [x, y, z] = e.point
      globe.go({ lat: Math.asin(z) / rad, lon: Math.atan2(y, x) / rad, zoom: 2.6 })
    }
    sync()
  }
  /** A numbered place was pressed on the globe. */
  function choose(e: Raised) {
    interrupt()
    if (scene) {
      views.live?.then((v) => v.pick?.(e.cell))
      return
    }
    today.odds()
    goTo(e)
  }
  const today = card({
    pick: see,
    retry: () => {
      ask()
      ahead?.then((feed) => feed.update())
    },
    place: (e) => {
      interrupt()
      today.close()
      goTo(e)
    },
  })
  const weekly = notice(({ lat, lon }) => {
    interrupt()
    weekly.close()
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
    if (news.added.length) {
      document.body.classList.remove('shaken')
      void document.body.offsetWidth
      document.body.classList.add('shaken')
      if (scene || checked('live-quakes')) news.added.forEach(globe.ping)
    }
    const big = news.added.reduce<Live | undefined>((a, b) => (a && a.mag >= b.mag ? a : b), undefined)
    if (big && big.mag >= 4.5) announce(big, see)
    // The forecast reads M5+, so a new one changes the odds at once.
    if (big && big.mag >= 5) ahead?.then((feed) => feed.update())
  })

  // The odds need a second or more of arithmetic, which a worker does once the
  // globe has arrived.
  let ahead: ReturnType<typeof source> | undefined
  /** The same forecast for a week, for the notice above the Live card. */
  async function highOdds(feed: Awaited<ReturnType<typeof source>>) {
    if (!feed.online) likely = weekly.failed()
    else {
      const record = await get<Past>('notice.json')
      const { spots } = await feed.at(record.days)
      const list = named(spots, record.limit, feed.bunch(record.days), (s) => label(s, feed.known))
      // One place goes by one name on both cards.
      likely = weekly.show(list.map((a) => ({ ...a, name: same(a, places)?.name ?? a.name })), record, feed.now * day)
    }
  }
  async function raise() {
    ahead = source(events, recentUrl)
    const feed = await ahead
    const renew = async () => {
      if (!feed.online) {
        places = []
        today.raised(places, 'The odds need recent earthquakes, and USGS did not answer.')
      } else {
        const { raised } = await feed.at(1)
        places = raised
          .map((s) => {
            const { now: p, quiet } = odds(s, feed.larger(5), feed.bunch(1))
            return { p, quiet, cell: s.cell, point: xyz(s.lat, s.lon), rank: 0, name: label(s, feed.known), chance: percent(p), size: 'M5+ in 24 hours', ratio: s.expected / s.usual, about: around(s, feed.known, feed.now) }
          })
          .sort((a, b) => b.p - a.p)
          .map((e, i) => ({ ...e, rank: i + 1 }))
        if (!places.some((e) => e.cell === picked)) picked = -1
        today.raised(places, places.length ? `Chance of M5+ within ${circle} km, next 24 hours` : 'No place is far above its quiet level now.')
      }
      if (!scene) sync()
      await highOdds(feed)
      if (!scene) sync()
    }
    feed.listen(() => renew().catch(console.error))
    await renew()
  }
  window.setTimeout(
    () =>
      raise().catch((error) => {
        console.error(error)
        today.raised([], 'The odds could not load. Reload to try again.')
        likely = weekly.failed()
      }),
    asked() ? 0 : 1800,
  )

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
        if (!scene) sync()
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
  $('globe').addEventListener('pointerdown', () => $('tour').getAttribute('aria-pressed') === 'true' && interrupt())
  cycle($('highlights'))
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
    if (!target.closest('#notice')) weekly.close()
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
    if (ending) return interrupt()
    if (!$('locations').hidden) locations(false)
    else if ($('controls').classList.contains('open')) mobile(false)
    else if ($('now').classList.contains('open')) today.close()
    else if ($('notice').classList.contains('open')) weekly.close()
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
  const views: Partial<Record<View, Promise<{ start?: () => void; stop?: () => void; pick?: (cell: number) => void }>>> = {}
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
    interrupt()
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
            visit: (e: Report) => see({ id: e.id, point: xyz(e.lat, e.lon), mag: e.mag, time: e.time * day, place: e.place }),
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
