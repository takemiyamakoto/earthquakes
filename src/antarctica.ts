// Antarctic research view in polar stereographic kilometres (EPSG:3031).
import './lab.css'
import { clamp, count, rad, type Pair } from './catalog.ts'
import { ramp } from './curvature-map.ts'
import { get } from './overlays.ts'
import { reach, surface, type Patch } from './patches.ts'

interface Fields {
  step_km: number
  size: number
  origin_km: number
  bed_10m: (number | null)[]
  temperature_150km: (number | null)[]
}
interface Site {
  name: string
  cell_months: number
  expected_from_stations: number
}
interface Test {
  gain: number
  interval: Pair
}
interface Rhythm {
  site: string
  depths: string
  events: number
  independent: number
  solar_day: number
  m2_tide: number
  fortnight: number
  stands_out: { solar_day: number; m2_tide: number; fortnight: number }
}
export interface Polar {
  events: number
  near_erebus: number
  elsewhere: { n: number; surface_node: number; depth_limit: number; subsurface: number; deep: number; precise: number }
  coverage: { share_watched_a_year: number[] }
  location: Record<'all' | 'subsurface' | 'deep', { cell_months: number; leave_one_sector_out: Record<string, Test>; rotation_null: Record<string, { gain: number; p: number; rotations: number }>; sites: Site[] }>
  deep_against_shallow: { deep: number; shallow: number; gradient_difference_k_per_100km: number; gradient_p: number }
  geometry: { events: number; 'flat over blob': Test; 'curved over flat': Test; patches: (Omit<Patch, 'origin'> & { origin: [number, number, number]; lat: number; lon: number; depth: number; dip: number; sheetlike: boolean; site: string; site_km: number })[] }
  rhythm: Rhythm[]
  cells: [number, number, number, number][]
}
type Events = { events: [number, number, number, number, number, number, number][]; omitted_near_erebus: number }

const E = Math.sqrt(6.69437999014e-3)
const t = (phi: number) => Math.tan(Math.PI / 4 - phi / 2) / ((1 - E * Math.sin(phi)) / (1 + E * Math.sin(phi))) ** (E / 2)
const p71 = 71 * rad
const scale = (6378.137 * Math.cos(p71)) / Math.sqrt(1 - (E * Math.sin(p71)) ** 2) / t(p71)
/** Kilometres right and up on the standard Antarctic map, true at 71° S. */
export function polar(lat: number, lon: number): Pair {
  const r = scale * t(-lat * rad)
  return [r * Math.sin(lon * rad), r * Math.cos(lon * rad)]
}
export function unpolar(x: number, y: number): Pair {
  const u = Math.hypot(x, y) / scale
  let phi = Math.PI / 2 - 2 * Math.atan(u)
  for (let i = 0; i < 8; i++) phi = Math.PI / 2 - 2 * Math.atan(u * ((1 - E * Math.sin(phi)) / (1 + E * Math.sin(phi))) ** (E / 2))
  return [-phi / rad, Math.atan2(x, y) / rad]
}

const places: Record<string, [number, number, string]> = {
  'Mount Erebus': [-77.53, 167.17, 'About 48,000 events, four in five of the catalog, lie within 50 km of this volcano. A dense network runs there year-round. We exclude them from every regional test.'],
  'David Glacier': [-75.3, 161, 'Published work links repeating events here to a glacier sliding over its bed. Our unsupervised fit places a thin, nearly level sheet beneath the glacier at a nominal depth of about 4 km, close to the shallow limit of what this catalog can resolve.'],
  'Mount Melbourne and Mount Rittmann': [-74, 165, 'This volcanic area holds several times more active cell-months than station coverage alone predicts.'],
  'Byrd Glacier': [-80.3, 160, 'One of the largest outlet glaciers through the Transantarctic Mountains, active well above the station-only expectation.'],
  'Executive Committee Range': [-77.4, -126, 'A compact cluster near 30 km depth. Published studies described deep volcanic events beneath this range. Our fit found the cluster without being told where to look.'],
  'Thwaites and Pine Island': [-75.2, -102, 'Fast-flowing glaciers over thin, warm lithosphere.'],
  'Whillans Ice Stream': [-84.3, -160, 'The ice stream lurches forward with the tides. Events here cluster at tidal periods even when the catalog places them more than 5 km down, so a resolved depth does not prove a tectonic source.'],
  'Gamburtsev Mountains': [-80.5, 76, 'One active cell-month in 21 years, against 1.4 expected from station coverage. The catalog cannot tell a quiet range from an unwatched one.'],
  'Lambert Graben': [-72, 68, 'No events, and almost none expected. No four stations on record stood close enough for long.'],
}
type Base = 'bed' | 'warm' | 'watch'
const bases: Record<Base, { label: string; ends: [string, string]; about: string }> = {
  bed: { label: 'Bedrock', ends: ['−2 km', '+3 km'], about: 'Rock surface beneath the ice, ETOPO 2022.' },
  warm: { label: 'Mantle temperature', ends: ['650 °C', '1,450 °C'], about: 'Modelled temperature at 150 km depth. The edge from violet to yellow is the change in lithospheric strength.' },
  watch: { label: 'Station coverage', ends: ['0 months', '5+ years'], about: 'Months from 2000 to 2020 with four stations on record within 200 km. Unshaded ground was hardly watched.' },
}
const classes = [
  { key: 'shallow', label: 'Shallow or unresolved', color: '#22a0b8' },
  { key: 'below', label: 'Below 5 km', color: '#e06a30' },
  { key: 'deep', label: 'Below 30 km', color: '#c9a7ff' },
] as const
const kind = ([, , z, , , , e]: Events['events'][number]) => (z >= 100 || z - e <= 5 ? 0 : z - e <= 30 ? 1 : 2)

export async function antarctica(host: HTMLElement) {
  const [study, { events }, fields, stations] = await Promise.all([
    get<Polar>('antarctica.json'),
    get<Events>('antarctica-events.json'),
    get<Fields>('antarctica-fields.json'),
    get<{ sites: [number, number, number, number][] }>('antarctica-stations.json'),
  ])
  let base: Base = 'bed',
    site = '',
    year = 2020,
    timer = 0
  const on = { shallow: true, below: true, deep: true, stations: false, patches: true }
  host.innerHTML = `
    <div class="lab-stage"><canvas id="polar" tabindex="0" role="application" aria-label="Map of Antarctic seismicity. Drag or use arrow keys to move, plus and minus to zoom."></canvas>
      <div class="lab-legend" id="polar-legend"></div><div id="polar-tip" class="glass lab-tip" hidden></div></div>
    <aside class="lab-side">
      <h1>Antarctica</h1>
      <p id="polar-note"></p>
      <fieldset><legend>Background</legend>
        <div class="segmented" id="polar-base" role="group" aria-label="Background">${Object.entries(bases).map(([k, b]) => `<button data-value="${k}">${b.label}</button>`).join('')}</div>
        <p class="fine" id="polar-about"></p></fieldset>
      <fieldset><legend>Events by nominal depth</legend>
        ${classes.map((c) => `<label class="toggle"><span class="key dot" style="--c:${c.color}">${c.label}</span><input type="checkbox" role="switch" data-layer="${c.key}" checked/></label>`).join('')}
        <p class="fine">Each class requires the reported depth error to clear the limit. The catalog does not say which events are tectonic, volcanic or glacial.</p></fieldset>
      <fieldset><legend>Overlays</legend>
        <label class="toggle">Fitted patches<input type="checkbox" role="switch" data-layer="patches" checked/></label>
        <label class="toggle">Stations on record<input type="checkbox" role="switch" data-layer="stations"/></label></fieldset>
      <fieldset><legend>Places, events against coverage</legend><div id="polar-sites"></div>
        <p class="fine">Cell-months with an event, then the number a station-only model expects within 100 km.</p></fieldset>
      <div class="lab-actions"><a class="action" href="#findings/antarctica">Read the results</a><button id="polar-home">Reset view</button></div>
    </aside>
    <div class="lab-time"><button id="polar-play" aria-label="Play years">▶</button><output id="polar-year"></output><input id="polar-range" type="range" min="2000" max="2020" value="2020" aria-label="Show events through year"/></div>`
  const el = <T extends HTMLElement = HTMLElement>(id: string) => host.querySelector('#' + id) as T
  const canvas = el<HTMLCanvasElement>('polar'),
    ctx = canvas.getContext('2d')!
  const view = { x: 0, y: 0, zoom: 1 }
  const points = events.map((e) => ({ e, at: polar(e[0], e[1]), kind: kind(e) }))
  const outline = study.geometry.patches.map((p) => ({
    p,
    ring: Array.from({ length: 49 }, (_, i) => {
      const a = (i * Math.PI) / 24
      const [lat, lon] = surface(p, reach * p.spread[0] * Math.cos(a), reach * p.spread[1] * Math.sin(a))
      return polar(lat, lon)
    }),
  }))
  const cells = study.cells.map(([lat, lon, months]) => ({ at: polar(lat, lon), months }))
  const rasters = new Map<Base, HTMLCanvasElement>()
  function raster(which: Base) {
    if (rasters.has(which)) return rasters.get(which)!
    const n = fields.size,
      out = document.createElement('canvas')
    out.width = out.height = n
    const c = out.getContext('2d')!,
      image = c.createImageData(n, n)
    for (let j = 0; j < n; j++)
      for (let i = 0; i < n; i++) {
        const k = j * n + i,
          at = 4 * ((n - 1 - j) * n + i)
        const bed = fields.bed_10m[k],
          warm = fields.temperature_150km[k]
        const rock = bed === null ? 0 : clamp((bed / 100 + 2) / 5, 0, 1)
        // Slope toward the upper left gives the bed some relief.
        const next = fields.bed_10m[k + 1] ?? bed ?? 0,
          shade = bed === null ? 0 : clamp((bed - next) / 90, -0.16, 0.2)
        const land = bed !== null && bed > -250
        let rgb = [18, 30, 44].map((v, q) => v + (rock + shade) * [92, 108, 124][q])
        if (which === 'warm' && warm !== null) {
          const tint = ramp[Math.round(255 * clamp((warm - 650) / 800, 0, 1))]
          rgb = rgb.map((v, q) => v * 0.3 + tint[q] * (land ? 0.36 : 0.14))
        }
        if (which === 'watch') rgb = rgb.map((v) => v * 0.6)
        image.data.set([...rgb.map((v) => clamp(v, 0, 255)), bed === null ? 0 : land ? 255 : 120], at)
      }
    c.putImageData(image, 0, 0)
    rasters.set(which, out)
    return out
  }
  let queue = 0
  const redraw = () => (queue ||= requestAnimationFrame(() => ((queue = 0), draw())))
  const metric = () => (Math.min(canvas.clientWidth, canvas.clientHeight) / 5600) * view.zoom
  const screen = ([x, y]: Pair): Pair => [canvas.clientWidth / 2 + (x - view.x) * metric(), canvas.clientHeight / 2 - (y - view.y) * metric()]
  function draw() {
    const [w, h] = [canvas.clientWidth, canvas.clientHeight]
    if (!w || !h) return
    const ratio = Math.min(devicePixelRatio, 2)
    if (canvas.width !== Math.round(w * ratio) || canvas.height !== Math.round(h * ratio)) [canvas.width, canvas.height] = [Math.round(w * ratio), Math.round(h * ratio)]
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0)
    ctx.fillStyle = '#070b11'
    ctx.fillRect(0, 0, w, h)
    const m = metric(),
      half = fields.step_km / 2
    const edge = -fields.origin_km + half
    const [left, top] = screen([-edge, edge])
    ctx.imageSmoothingEnabled = true
    ctx.imageSmoothingQuality = 'high'
    ctx.drawImage(raster(base), left, top, 2 * edge * m, 2 * edge * m)
    if (base === 'watch') {
      const s = 64 * m
      for (const c of cells) {
        if (!c.months) continue
        const [x, y] = screen(c.at)
        ctx.fillStyle = `rgba(${ramp[Math.round(255 * clamp(c.months / 60, 0, 1))].join(',')},.6)`
        ctx.fillRect(x - s / 2, y - s / 2, s + 0.5, s + 0.5)
      }
    }
    ctx.strokeStyle = '#c6dcf02e'
    ctx.lineWidth = 0.8
    ctx.beginPath()
    for (const lat of [-85, -80, -75, -70, -65]) {
      const [x, y] = screen([0, 0])
      const r = polar(lat, 0)[1] * m
      ctx.moveTo(x + r, y)
      ctx.arc(x, y, r, 0, 2 * Math.PI)
    }
    for (let lon = 0; lon < 360; lon += 30) {
      ctx.moveTo(...screen(polar(-88, lon)))
      ctx.lineTo(...screen(polar(-62, lon)))
    }
    ctx.stroke()
    const day = (year + 1 - 2000) * 365.25
    const size = clamp(1.3 * Math.sqrt(view.zoom), 1.3, 4.5)
    // Time order, so no depth class hides the others.
    ctx.globalAlpha = 0.7
    for (const { e, at, kind: own } of points) {
      if (e[4] > day || !on[classes[own].key]) continue
      const [x, y] = screen(at)
      ctx.fillStyle = classes[own].color
      ctx.beginPath()
      ctx.arc(x, y, size, 0, 2 * Math.PI)
      ctx.fill()
    }
    ctx.globalAlpha = 1
    if (on.stations) {
      ctx.fillStyle = '#f2f8ff'
      ctx.beginPath()
      for (const [lat, lon, a, b] of stations.sites) {
        if (a > year || b < 2000) continue
        const [x, y] = screen(polar(lat, lon))
        ctx.moveTo(x, y - 3.4)
        ctx.lineTo(x + 3.2, y + 2.4)
        ctx.lineTo(x - 3.2, y + 2.4)
      }
      ctx.fill()
    }
    if (on.patches)
      for (const { p, ring } of outline) {
        ctx.beginPath()
        for (const q of ring) ctx.lineTo(...screen(q))
        ctx.setLineDash(p.sheetlike ? [] : [4, 3])
        ctx.lineWidth = p.sheetlike ? 1.8 : 1.1
        ctx.strokeStyle = p.sheetlike ? '#5cf5c9' : '#e8eef6b0'
        ctx.stroke()
      }
    ctx.setLineDash([])
    ctx.font = '500 12px Sora, system-ui, sans-serif'
    ctx.textAlign = 'left'
    ctx.lineWidth = 3
    for (const [name, [lat, lon]] of Object.entries(places)) {
      const [x, y] = screen(polar(lat, lon))
      const chosen = name === site
      ctx.beginPath()
      ctx.arc(x, y, chosen ? 7 : 4.5, 0, 2 * Math.PI)
      ctx.strokeStyle = chosen ? '#fff' : '#ffffffb0'
      ctx.lineWidth = chosen ? 2.2 : 1.3
      ctx.stroke()
      // Five sites crowd the Ross Sea, so most names wait for a closer view.
      if (!chosen && view.zoom < 2.6 && !['Mount Erebus', 'Whillans Ice Stream', 'Gamburtsev Mountains', 'Lambert Graben', 'Thwaites and Pine Island', 'Executive Committee Range'].includes(name)) continue
      const wide = ctx.measureText(name).width
      const at = x + wide + 14 > w ? x - wide - 11 : x + 10
      ctx.strokeStyle = '#060a10d9'
      ctx.lineWidth = 3.5
      ctx.strokeText(name, at, y + 4)
      ctx.fillStyle = chosen ? '#fff' : '#dbe6f2'
      ctx.fillText(name, at, y + 4)
    }
  }
  const observed = new Map(study.location.all.sites.map((s) => [s.name, s]))
  function update() {
    el('polar-base').querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.value === base)))
    el('polar-about').textContent = bases[base].about
    const [a, b] = bases[base].ends
    const bar = base === 'bed' ? 'linear-gradient(90deg,#121e2c,#8aaaca)' : `linear-gradient(90deg,${[0, 64, 128, 192, 255].map((i) => `rgb(${ramp[i].join(',')})`).join(',')})`
    el('polar-legend').innerHTML = `<div class="scale"><span>${a}</span><i style="background:${bar}"></i><span>${b}</span></div>${on.patches ? '<span class="key" style="--c:#5cf5c9">Thin patch</span><span class="key" style="--c:#c5ced9">Broad cluster</span>' : ''}`
    el('polar-year').textContent = year === 2020 ? '2000–2020' : 'through ' + year
    el<HTMLInputElement>('polar-range').value = String(year)
    el('polar-note').textContent = site
      ? places[site][2]
      : `A public catalog lists ${count(study.events)} events from 2000 to 2020. ${Math.round((100 * study.near_erebus) / study.events)}% sit beside Mount Erebus. The rest follow the instruments, so read every gap against station coverage.`
    el('polar-sites').innerHTML = Object.keys(places)
      .map((name) => {
        const s = observed.get(name)!
        const top = 240
        return `<button data-site="${name}" aria-pressed="${name === site}"><span>${name}</span><i><b style="width:${(100 * Math.min(top, s.cell_months)) / top}%"></b><u style="left:${(100 * Math.min(top, s.expected_from_stations)) / top}%"></u></i><em>${count(s.cell_months)} / ${s.expected_from_stations < 10 ? s.expected_from_stations.toFixed(1) : Math.round(s.expected_from_stations)}</em></button>`
      })
      .join('')
    el('polar-sites').querySelectorAll<HTMLButtonElement>('button').forEach((b) => (b.onclick = () => pick(b.dataset.site!)))
    redraw()
  }
  function pick(name: string) {
    site = site === name ? '' : name
    if (site) {
      const [lat, lon] = places[site]
      ;[view.x, view.y] = polar(lat, lon)
      view.zoom = 5
    }
    update()
    if (site) el('polar-sites').querySelector<HTMLButtonElement>(`[data-site="${site}"]`)?.focus({ preventScroll: true })
  }
  const play = (go: boolean) => {
    clearInterval(timer)
    timer = 0
    el('polar-play').textContent = go ? '❚❚' : '▶'
    el('polar-play').setAttribute('aria-label', go ? 'Pause years' : 'Play years')
    if (!go) return
    if (year >= 2020) year = 1999
    timer = window.setInterval(() => {
      if (host.hidden || year >= 2020) return play(false)
      year++
      update()
    }, 420)
  }
  el('polar-base').querySelectorAll('button').forEach((b) => (b.onclick = () => ((base = b.dataset.value as Base), update())))
  host.querySelectorAll<HTMLInputElement>('[data-layer]').forEach((i) => (i.onchange = () => ((on[i.dataset.layer as keyof typeof on] = i.checked), update())))
  el('polar-range').oninput = (e) => (play(false), (year = Number((e.target as HTMLInputElement).value)), update())
  el('polar-play').onclick = () => play(!timer)
  el('polar-home').onclick = () => ((site = ''), Object.assign(view, { x: 0, y: 0, zoom: 1 }), update())
  const zoom = (k: number, at?: Pair) => {
    const before = metric()
    view.zoom = clamp(view.zoom * k, 0.8, 40)
    if (at) {
      const [dx, dy] = [at[0] - canvas.clientWidth / 2, canvas.clientHeight / 2 - at[1]]
      view.x += dx / before - dx / metric()
      view.y += dy / before - dy / metric()
    }
    redraw()
  }
  const tip = el('polar-tip'),
    pointers = new Map<number, PointerEvent>()
  let moved = 0
  const apart = () => {
    const [a, b] = [...pointers.values()]
    return Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY)
  }
  canvas.onpointerdown = (e) => {
    canvas.setPointerCapture(e.pointerId)
    pointers.set(e.pointerId, e)
    moved = 0
    tip.hidden = true
  }
  canvas.onpointerup = canvas.onpointercancel = (e) => {
    pointers.delete(e.pointerId)
    if (e.type !== 'pointerup' || moved > 4) return
    const near = Object.entries(places).map(([name, [lat, lon]]) => [name, Math.hypot(...([0, 1].map((k) => screen(polar(lat, lon))[k] - [e.offsetX, e.offsetY][k]) as Pair))] as const)
    const [name, d] = near.reduce((a, b) => (b[1] < a[1] ? b : a))
    if (d < 16) pick(name)
  }
  canvas.onpointerleave = () => (tip.hidden = true)
  canvas.onpointermove = (e) => {
    const old = pointers.get(e.pointerId)
    if (old) {
      const before = pointers.size === 2 ? apart() : 0
      pointers.set(e.pointerId, e)
      moved += Math.hypot(e.clientX - old.clientX, e.clientY - old.clientY)
      if (before) return zoom(apart() / before)
      view.x -= (e.clientX - old.clientX) / metric()
      view.y += (e.clientY - old.clientY) / metric()
      return void redraw()
    }
    if (e.pointerType !== 'mouse') return
    let best = 60,
      hit: (typeof points)[number] | undefined
    for (const p of points) {
      if (!on[classes[p.kind].key] || p.e[4] > (year + 1 - 2000) * 365.25) continue
      const [x, y] = screen(p.at)
      const d = (x - e.offsetX) ** 2 + (y - e.offsetY) ** 2
      if (d < best) [best, hit] = [d, p]
    }
    tip.hidden = !hit
    if (!hit) return
    const [, , z, mag, day, eh, ez] = hit.e
    const date = new Date(Date.UTC(2000, 0, 1 + day)).toISOString().slice(0, 10)
    tip.textContent = `M${mag.toFixed(1)} · ${date} · depth ${z >= 100 ? '100 km or more' : z < 1 ? 'at the surface limit' : `${z} ± ${ez} km`} · location ± ${eh} km`
    tip.style.left = Math.min(canvas.clientWidth - tip.offsetWidth - 10, e.offsetX + 12) + 'px'
    tip.style.top = Math.max(6, e.offsetY - tip.offsetHeight - 10) + 'px'
  }
  canvas.addEventListener('wheel', (e) => (e.preventDefault(), zoom(Math.exp(-clamp(e.deltaY, -120, 120) * 0.002), [e.offsetX, e.offsetY])), { passive: false })
  canvas.onkeydown = (e) => {
    const step = 300 / view.zoom
    const move: Record<string, () => void> = { ArrowLeft: () => (view.x -= step), ArrowRight: () => (view.x += step), ArrowUp: () => (view.y += step), ArrowDown: () => (view.y -= step), '+': () => zoom(1.3), '=': () => zoom(1.3), '-': () => zoom(0.77) }
    if (!move[e.key]) return
    e.preventDefault()
    move[e.key]()
    redraw()
  }
  new ResizeObserver(redraw).observe(canvas)
  update()
  return { stop: () => play(false) }
}
