// Regional sections: reported hypocenters, fitted sheets and independent slabs
// in one rotatable volume. Horizontal distances use an azimuthal equidistant
// projection about the region center, and depth is measured from sea level.
import './lab.css'
import { calm } from './motion.ts'
import { band, clamp, colors, count, frame, rad, type Feature, type Quake, type XYZ } from './catalog.ts'
import { ramp } from './curvature-map.ts'
import { orbit, project, Renderer, type Camera, type Dots, type Limits, type Mesh } from './gl.ts'
import { crossings, depth as firstDepth, supportXY } from './manifolds.ts'
import { bend, dip, reach, surface, uncertainty, type Seam, type Sheet } from './patches.ts'

export interface Structures {
  fit: { years: [number, number]; events: number; excluded: number }
  patches: Sheet[]
  seams: Seam[]
}
interface Slabs {
  step: number
  slabs: Record<string, number[][]>
}
interface Quality {
  depth_error_km: (number | null)[]
}
interface Region {
  name: string
  center: [number, number]
  radius: number
  yaw: number
  look: string
}
export const regions: Record<string, Region> = {
  tonga: { name: 'Tonga', center: [-20.5, -178.2], radius: 700, yaw: 0.35, look: 'The Pacific plate sinks west to 700 km. Turn on Slab2, then compare its bend with the fitted sheets.' },
  japan: { name: 'Japan', center: [37.5, 140], radius: 750, yaw: 0.25, look: 'Two slabs meet beneath central Japan. Look for sheets that change direction near 36° N.' },
  indonesia: { name: 'Indonesia', center: [-6.5, 124], radius: 1150, yaw: 1.2, look: 'The slab under the Banda Sea curls around its own arc. Color by dip to follow the turn.' },
  kamchatka: { name: 'Kamchatka', center: [52.5, 158.5], radius: 650, yaw: 0.9, look: 'Play 2025. After the July magnitude 8.8, 57% of the reported depths are defaults such as 10 or 35 km, so the sequence says little about sheet shape.' },
  mariana: { name: 'Mariana', center: [18, 145.8], radius: 600, yaw: 0.1, look: 'Turn on Slab2, which stops near 310 km here. Below it, 56 earthquakes since 1990 trace one nearly vertical sheet from about 420 to 620 km.' },
  andes: { name: 'Andes', center: [-21, -67.5], radius: 900, yaw: 0.2, look: 'Of 797 earthquakes, one lies between 300 and 500 km deep. The sheets stop above that gap, and too few deep events exist to fit one below it.' },
}

type Tone = 'support' | 'curvature' | 'dip' | 'error'
type Model = 'sheets' | 'first' | 'none'
interface State {
  region: string
  tone: Tone
  model: Model
  slab: boolean
  pins: boolean
  bars: boolean
  depth: [number, number]
  cut: number
  stretch: number
  months: number
}
const total = 132
const defaults = (region: string): State => ({
  region, tone: 'support', model: 'sheets', slab: false, pins: true, bars: false, depth: [0, 700], cut: 100, stretch: 1, months: total,
})
const tones: Record<Tone, { label: string; max: number; unit: string; about: string }> = {
  support: { label: 'Repeat fits', max: 1, unit: '', about: 'Violet sheets reappear within 15 km and 20° in separate fits to 1990–2014 and 2015–2023. Gray sheets do not.' },
  curvature: { label: 'Curvature', max: 5, unit: ' / 1,000 km', about: 'Largest absolute principal curvature of each sheet.' },
  dip: { label: 'Dip', max: 90, unit: '°', about: 'Angle from horizontal. Bright sheets are close to vertical.' },
  error: { label: 'Uncertainty', max: 15, unit: ' km', about: 'Standard error of the fitted height from scatter and event count. It omits doubt about which events belong together.' },
}
/** Depths the catalog assigns by convention when it cannot resolve them. */
export const pinned = (z: number) => z === 5 || z === 10 || z === 33 || z === 35 || (z >= 100 && z % 50 === 0)

const get = async <T>(file: string): Promise<T> => {
  const r = await fetch('./data/' + file)
  if (!r.ok) throw new Error(file + ' ' + r.status)
  return r.json()
}
let shared: Promise<[Structures, Slabs, Quality]> | undefined
const load = () => (shared ??= Promise.all([get<Structures>('structures.json'), get<Slabs>('slab2.json'), get<Quality>('quality.json')]))
export const structures = () => load().then((all) => all[0])

export function parse(text: string): State | undefined {
  const [path, query = ''] = text.replace(/^#lab\/?/, '').split('?')
  const region = path || 'tonga'
  if (!Object.hasOwn(regions, region)) return
  const q = new URLSearchParams(query),
    s = defaults(region)
  const number = (key: string, low: number, high: number, other: number) => {
    const v = q.has(key) ? Number(q.get(key)) : NaN
    return Number.isFinite(v) ? clamp(v, low, high) : other
  }
  if (Object.hasOwn(tones, q.get('color') ?? '')) s.tone = q.get('color') as Tone
  if (['sheets', 'first', 'none'].includes(q.get('model')!)) s.model = q.get('model') as Model
  s.slab = q.get('slab') === '1'
  s.pins = q.get('pins') !== '0'
  s.bars = q.get('bars') === '1'
  s.depth = [number('top', 0, 700, 0), number('base', 0, 700, 700)]
  if (s.depth[0] > s.depth[1]) s.depth.reverse()
  s.cut = number('cut', 0, 100, 100)
  s.stretch = number('stretch', 1, 5, 1)
  s.months = Math.round(number('months', 1, total, total))
  return s
}
export function link(s: State) {
  const d = defaults(s.region),
    q = new URLSearchParams()
  if (s.tone !== d.tone) q.set('color', s.tone)
  if (s.model !== d.model) q.set('model', s.model)
  if (s.slab) q.set('slab', '1')
  if (!s.pins) q.set('pins', '0')
  if (s.bars) q.set('bars', '1')
  if (s.depth[0] > 0) q.set('top', String(s.depth[0]))
  if (s.depth[1] < 700) q.set('base', String(s.depth[1]))
  if (s.cut < 100) q.set('cut', String(s.cut))
  if (s.stretch !== 1) q.set('stretch', String(s.stretch))
  if (s.months < total) q.set('months', String(s.months))
  const text = q.toString()
  return '#lab/' + s.region + (text ? '?' + text : '')
}

/** Azimuthal equidistant km east and north of a center. */
export function plan([lat0, lon0]: [number, number]) {
  const [s0, c0] = [Math.sin(lat0 * rad), Math.cos(lat0 * rad)]
  return (lat: number, lon: number): [number, number] => {
    const [s, c, l] = [Math.sin(lat * rad), Math.cos(lat * rad), (lon - lon0) * rad]
    const [x, y, z] = [c * Math.sin(l), c0 * s - s0 * c * Math.cos(l), s0 * s + c0 * c * Math.cos(l)]
    const h = Math.hypot(x, y)
    const k = h < 1e-12 ? 6371 : (6371 * Math.atan2(h, z)) / h
    return [x * k, y * k]
  }
}

const rgb = (hex: string): [number, number, number] => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255) as [number, number, number]
const scaled = (v: number) => ramp[Math.round(255 * clamp(v, 0, 1))].map((c) => c / 255) as [number, number, number]

class Builder {
  at: number[] = []
  color: number[] = []
  add(p: XYZ, c: readonly number[], alpha: number) {
    this.at.push(...p)
    this.color.push(c[0], c[1], c[2], alpha)
  }
  done(): Mesh {
    return { at: new Float32Array(this.at), color: new Float32Array(this.color) }
  }
}
type Corner = { p: XYZ; c: readonly number[]; a: number }
// A square lattice bent onto the support ellipse, two triangles per tile.
function sheet(out: Builder, lines: Builder, steps: number, corner: (u: number, v: number) => Corner) {
  const grid = Array.from({ length: steps + 1 }, (_, i) =>
    Array.from({ length: steps + 1 }, (_, j) => {
      const [u, v] = [(2 * i) / steps - 1, (2 * j) / steps - 1]
      return corner(u * Math.sqrt(1 - (v * v) / 2), v * Math.sqrt(1 - (u * u) / 2))
    }),
  )
  const put = (b: Builder, k: Corner, alpha = k.a) => b.add(k.p, k.c, alpha)
  for (let i = 0; i < steps; i++)
    for (let j = 0; j < steps; j++) {
      const [a, b, c, d] = [grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]]
      if ([a, b, c, d].every((k) => k.p[2] < 0 || k.p[2] > 700)) continue
      for (const k of [a, b, c, a, c, d]) put(out, k)
      if (i % 4 === 0) for (const k of [a, d]) put(lines, k, 0.4)
      if (j % 4 === 0) for (const k of [a, b]) put(lines, k, 0.4)
      if (i === steps - 1) for (const k of [b, c]) put(lines, k, 0.4)
      if (j === steps - 1) for (const k of [d, c]) put(lines, k, 0.4)
    }
}

const icon = (path: string) => `<svg viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true">${path}</svg>`

export async function lab(host: HTMLElement, events: Quake[], first: Feature[], start: State, moved: (hash: string) => void) {
  const [world, slabs, quality] = await load()
  const boundary: [number, number][][] = (await fetch('./plates/PB2002_boundaries.json').then((r) => r.json())).features.map(
    (f: { geometry: { coordinates: [number, number][] } }) => f.geometry.coordinates,
  )
  let state = start
  host.innerHTML = `
    <div class="lab-stage">
      <canvas id="lab-gl" tabindex="0" role="application" aria-label="Three-dimensional section. Drag or use arrow keys to rotate, plus and minus to zoom." aria-describedby="lab-summary"></canvas>
      <canvas id="lab-over" aria-hidden="true"></canvas>
      <div id="lab-tip" class="glass" hidden></div>
      <div class="lab-legend" id="lab-legend"></div>
    </div>
    <aside class="lab-side">
      <div class="lab-tabs" role="group" aria-label="Region">${Object.entries(regions).map(([k, r]) => `<button data-region="${k}">${r.name}</button>`).join('')}<a href="#antarctica">Antarctica</a></div>
      <h1 id="lab-name"></h1>
      <p id="lab-look"></p>
      <dl id="lab-summary" class="lab-facts"></dl>
      <fieldset><legend>Geometry</legend>
        <div class="segmented" id="lab-model" role="group" aria-label="Model">
          <button data-value="sheets">Revised</button><button data-value="first">First model</button><button data-value="none">None</button></div>
        <div class="segmented" id="lab-tone" role="group" aria-label="Sheet color">${Object.entries(tones).map(([k, t]) => `<button data-value="${k}">${t.label}</button>`).join('')}</div>
        <p class="fine" id="lab-about"></p>
        <label class="toggle">USGS Slab2 surface<input type="checkbox" role="switch" id="lab-slab" /></label>
      </fieldset>
      <fieldset><legend>Earthquakes</legend>
        <label class="toggle">Default depths<input type="checkbox" role="switch" id="lab-pins" /></label>
        <label class="toggle">Reported depth error<input type="checkbox" role="switch" id="lab-bars" /></label>
      </fieldset>
      <fieldset><legend>Slice</legend>
        <label class="slide">Top<input type="range" id="lab-top" min="0" max="700" step="10" /><output></output></label>
        <label class="slide">Base<input type="range" id="lab-base" min="0" max="700" step="10" /><output></output></label>
        <label class="slide">Cutaway<input type="range" id="lab-cut" min="0" max="100" step="1" /><output></output></label>
        <label class="slide">Vertical<input type="range" id="lab-stretch" min="1" max="5" step="0.5" /><output></output></label>
      </fieldset>
      <div class="lab-actions"><button id="lab-share" class="action">Copy link</button><button id="lab-home">Reset view</button></div>
    </aside>
    <div class="lab-time">
      <button id="lab-play" aria-label="Play sequence">${icon('<path d="M6 4v12l10-6z"/>')}</button>
      <output id="lab-date"></output>
      <input type="range" id="lab-months" min="1" max="${total}" aria-label="Show events through month" />
    </div>`
  const el = <T extends HTMLElement = HTMLElement>(id: string) => host.querySelector('#' + id) as T
  const canvas = el<HTMLCanvasElement>('lab-gl'),
    over = el<HTMLCanvasElement>('lab-over')
  const gl = new Renderer(canvas)
  let camera: Camera = { yaw: 0, tilt: 0.42, zoom: 1.3 }
  let region = regions[state.region]
  let shown: { quake: Quake; at: XYZ; pin: boolean }[] = []
  let deepest = 700
  let matrix: number[] = []
  let queue = 0,
    timer = 0
  const redraw = () =>
    (queue ||= requestAnimationFrame((now) => {
      queue = 0
      if (flight) {
        const { from, start } = flight
        const t = clamp((now - start) / 1500, 0, 1),
          k = 1 - (1 - t) ** 3
        const to = { yaw: region.yaw, tilt: 0.42, zoom: 1.3 }
        camera = { yaw: from.yaw + (to.yaw - from.yaw) * k, tilt: from.tilt + (to.tilt - from.tilt) * k, zoom: from.zoom + (to.zoom - from.zoom) * k }
        if (t === 1) flight = undefined
        else redraw()
      }
      draw()
    }))
  // The camera swings into a region's opening view. Any touch takes over.
  let flight: { from: Camera; start: number } | undefined
  function glide(from: Camera) {
    flight = { from: { ...from }, start: calm.matches ? -1e9 : performance.now() }
    redraw()
  }

  function limits(): Limits {
    const r = region.radius
    return { depth: state.depth, cut: state.cut >= 100 ? 1e6 : (state.cut / 50 - 1) * r, angle: cutAngle, rim: r * 1.01, months: [0, state.months], flash: state.months < total, stretch: state.stretch }
  }
  // The cutaway stays fixed to the region, facing its opening view.
  let cutAngle = 0

  function draw() {
    const [w, h] = [canvas.clientWidth, canvas.clientHeight]
    if (!w || !h) return
    const middle = (Math.min(deepest, state.depth[1]) * state.stretch) / 2
    matrix = orbit(camera, region.radius, middle, w / h)
    gl.draw(matrix, limits(), [
      ['floor', 'lines'],
      ['bars', 'lines'],
      ['quakes', 'dots'],
      ['slab', 'faces'],
      ['faces', 'faces'],
      ['mesh', 'lines'],
      ['seams', 'faces'],
    ])
    label(w, h)
  }
  function label(w: number, h: number) {
    const ratio = Math.min(devicePixelRatio, 2)
    if (over.width !== w * ratio || over.height !== h * ratio) [over.width, over.height] = [w * ratio, h * ratio]
    const c = over.getContext('2d')!
    c.setTransform(ratio, 0, 0, ratio, 0, 0)
    c.clearRect(0, 0, w, h)
    c.font = '11px Plex'
    c.fillStyle = '#b4c8da'
    c.textAlign = 'center'
    const r = region.radius
    const to = (p: XYZ) => project(matrix, p, state.stretch, w, h)
    const letters: number[][] = []
    for (const [name, x, y] of [['N', 0, 1], ['E', 1, 0], ['S', 0, -1], ['W', -1, 0]] as const) {
      const p = to([x * r * 1.06, y * r * 1.06, 0])
      if (p) c.fillText(name, p[0], p[1] + 4), letters.push([p[0], p[1]])
    }
    // Depth ruler on whichever rim point is furthest right on screen.
    const rim = Array.from({ length: 24 }, (_, i) => (i * Math.PI) / 12).map((a): XYZ => [r * Math.cos(a), r * Math.sin(a), 0])
    const right = rim.reduce((a, b) => ((to(b)?.[0] ?? 0) > (to(a)?.[0] ?? 0) ? b : a))
    c.strokeStyle = '#7293b08c'
    c.lineWidth = 1
    c.textAlign = 'left'
    c.beginPath()
    const step = deepest > 350 ? 100 : 50
    for (let z = 0; z <= deepest + 1; z += step) {
      const p = to([right[0], right[1], z])
      if (!p) continue
      if (z) c.lineTo(p[0], p[1])
      else c.moveTo(p[0], p[1])
    }
    c.stroke()
    for (let z = 0; z <= deepest + 1; z += step) {
      const p = to([right[0], right[1], z])
      const crowded = p && letters.some((q) => Math.abs(q[1] - p[1]) < 16 && q[0] > p[0] - 12 && q[0] < p[0] + 48)
      if (p && !crowded && camera.tilt < 1.3) c.fillText(z + ' km', Math.min(w - 48, p[0] + 7), p[1] + 4)
    }
  }

  function dots(): Dots {
    const at: number[] = [],
      color: number[] = [],
      look: number[] = []
    for (const { quake, at: p, pin } of shown) {
      at.push(...p)
      color.push(...(pin ? [0.47, 0.53, 0.6] : rgb(colors[band(quake.depth)])), pin ? 0.55 : 0.95)
      look.push(clamp(2.6 + (quake.mag - 4.8) * 2.6, 2.6, 12), quake.month)
    }
    return { at: new Float32Array(at), color: new Float32Array(color), look: new Float32Array(look) }
  }

  function geometry() {
    const flat = plan(region.center),
      far = region.radius
    const at = ([lat, lon, z]: XYZ): XYZ => [...flat(lat, lon), z]
    const faces = new Builder(),
      mesh = new Builder(),
      seams = new Builder()
    // A crossing is drawn as a thin upright ribbon, which stays visible in WebGL.
    const ribbon = (path: [XYZ, XYZ][], alpha: number) => {
      const mint = rgb('#5cf5c9'),
        half = far / 260
      for (const [a, b] of path.map((s) => s.map(at) as [XYZ, XYZ])) {
        const n = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]) || 1
        const side: XYZ[] = [
          [0, 0, half],
          [(-(b[1] - a[1]) / n) * half, ((b[0] - a[0]) / n) * half, 0],
        ]
        for (const d of side) {
          const q = (p: XYZ, k: number): XYZ => [p[0] + k * d[0], p[1] + k * d[1], p[2] + k * d[2]]
          for (const p of [q(a, 1), q(b, 1), q(b, -1), q(a, 1), q(b, -1), q(a, -1)]) seams.add(p, mint, alpha)
        }
      }
    }
    if (state.model === 'sheets') {
      const { tone } = state,
        { max } = tones[tone]
      for (const p of world.patches) {
        if (!p.sheet || Math.hypot(...flat(p.center[0], p.center[1])) > far * 0.92) continue
        sheet(faces, mesh, 20, (s, t) => {
          const [u, v] = [reach * s * p.spread[0], reach * t * p.spread[1]]
          const value = { support: 0, curvature: 1000 * bend(p, u, v), dip: tone === 'dip' ? dip(p, u, v) : 0, error: uncertainty(p, u, v) }[tone]
          const c = tone === 'support' ? rgb(p.replicated ? '#a884ff' : '#7f8b9b') : scaled(value / max)
          return { p: at(surface(p, u, v)), c, a: (tone === 'support' ? 0.24 : 0.5) * (1 - 0.6 * Math.hypot(s, t) ** 2) }
        })
      }
      for (const s of world.seams)
        if (Math.hypot(...flat(s.path[0][0][0], s.path[0][0][1])) < far * 0.92) ribbon(s.path, s.earlier >= 0.5 && s.later >= 0.5 ? 1 : 0.4)
    }
    if (state.model === 'first')
      for (const f of first) {
        const lat = Math.asin(f.point[2]) / rad,
          lon = Math.atan2(f.point[1], f.point[0]) / rad
        if (Math.hypot(...flat(lat, lon)) > far * 0.92) continue
        const { unproject } = frame(f)
        const place = (x: number, y: number, z: number): XYZ => {
          const q = unproject(x, y)
          return at([Math.asin(clamp(q[2], -1, 1)) / rad, Math.atan2(q[1], q[0]) / rad, z])
        }
        f.surface.sheets.forEach((s, i) =>
          sheet(faces, mesh, 20, (u, v) => {
            const [x, y] = supportXY(s, u, v)
            return { p: place(x, y, firstDepth(s.coef, x, y)), c: rgb(i ? '#63cdff' : '#c5a8ff'), a: 0.24 }
          }),
        )
        const path = crossings(f).map(([a, b]) => [a, b].map((p) => {
          const q = unproject(p[0], p[1])
          return [Math.asin(clamp(q[2], -1, 1)) / rad, Math.atan2(q[1], q[0]) / rad, p[2]] as XYZ
        }) as [XYZ, XYZ])
        ribbon(path, 1)
      }
    gl.set('faces', faces.done())
    gl.set('mesh', mesh.done())
    gl.set('seams', seams.done())
    const slab = new Builder()
    if (state.slab)
      for (const runs of Object.values(slabs.slabs)) {
        const node = new Map<number, number>()
        for (const [i, j, ...z] of runs) z.forEach((d, k) => node.set(i * 10000 + j + k, d / 10))
        for (const [key, z] of node) {
          const i = Math.floor((key + 5000) / 10000),
            j = key - i * 10000
          const other = [key + 1, key + 10001, key + 10000].map((k) => node.get(k))
          if (other.some((d) => d === undefined)) continue
          const quad = [[i, j, z], [i, j + 1, other[0]!], [i + 1, j + 1, other[1]!], [i + 1, j, other[2]!]].map(([a, b, d]) => at([a / 5, b / 5, d]))
          if (quad.some((p) => Math.hypot(p[0], p[1]) > far)) continue
          for (const k of [0, 1, 2, 0, 2, 3]) slab.add(quad[k], [0.13, 0.63, 0.72], 0.26)
        }
      }
    gl.set('slab', slab.done())
  }

  function quakes() {
    const flat = plan(region.center)
    shown = events.flatMap((quake) => {
      const [x, y] = flat(quake.lat, quake.lon)
      const pin = pinned(quake.depth)
      return Math.hypot(x, y) < region.radius && (state.pins || !pin) ? [{ quake, at: [x, y, quake.depth] as XYZ, pin }] : []
    })
    gl.set('quakes', dots())
    const bars = new Builder()
    if (state.bars)
      for (const { quake, at, pin } of shown) {
        const e = quality.depth_error_km[events.indexOf(quake)]
        if (!e || pin) continue
        for (const s of [-1, 1]) bars.add([at[0], at[1], Math.max(0, at[2] + s * e)], [0.8, 0.86, 0.94], 0.28)
      }
    gl.set('bars', bars.done())
    deepest = Math.min(700, Math.max(100, Math.ceil(shown.reduce((m, p) => Math.max(m, p.at[2]), 0) / 50) * 50))
  }

  function floor() {
    const b = new Builder(),
      r = region.radius
    const steel = [0.45, 0.58, 0.69]
    for (let i = 0; i < 96; i++)
      for (const k of [i, i + 1]) b.add([r * Math.cos((k * Math.PI) / 48), r * Math.sin((k * Math.PI) / 48), 0], steel, 0.55)
    for (let i = -4; i <= 4; i++) {
      const d = (r * i) / 5,
        l = Math.sqrt(r * r - d * d)
      for (const p of [[d, -l], [d, l], [-l, d], [l, d]]) b.add([p[0], p[1], 0], steel, 0.16)
    }
    const flat = plan(region.center)
    for (const line of boundary)
      for (let i = 1; i < line.length; i++) {
        const [p, q] = [line[i - 1], line[i]].map(([lon, lat]) => flat(lat, lon))
        if (Math.hypot(...p) < r && Math.hypot(...q) < r) for (const k of [p, q]) b.add([k[0], k[1], 0], rgb('#65dced'), 0.9)
      }
    gl.set('floor', b.done())
  }

  function facts() {
    const flat = plan(region.center)
    const inside = (lat: number, lon: number) => Math.hypot(...flat(lat, lon)) < region.radius
    const sheets = world.patches.filter((p) => p.sheet && inside(p.center[0], p.center[1]))
    const seams = world.seams.filter((s) => inside(s.path[0][0][0], s.path[0][0][1]))
    const near = events.filter((e) => inside(e.lat, e.lon))
    const pins = near.filter((e) => pinned(e.depth)).length
    const slab = sheets.filter((p) => p.slab).map((p) => p.slab!)
    const middle = (v: number[]) => v.sort((a, b) => a - b)[v.length >> 1]
    const rows: [string, string][] = [
      ['Earthquakes, 2015–2025', count(near.length)],
      ['With a default depth', Math.round((100 * pins) / Math.max(1, near.length)) + '%'],
    ]
    if (state.model === 'sheets') {
      rows.push(['Fitted sheets', count(sheets.length)], ['Found again in both periods', count(sheets.filter((p) => p.replicated).length)])
      if (slab.length) rows.push(['Median angle to Slab2', Math.round(middle(slab.map((s) => s.angle))) + '°'])
      rows.push(['Crossings', count(seams.length)], ['Found again in both periods', count(seams.filter((s) => s.earlier >= 0.5 && s.later >= 0.5).length)])
    }
    el('lab-summary').innerHTML = rows.map(([a, b]) => `<div><dt>${a}</dt><dd>${b}</dd></div>`).join('')
  }

  function controls() {
    host.querySelectorAll<HTMLButtonElement>('[data-region]').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.region === state.region)))
    for (const [id, value] of [['lab-model', state.model], ['lab-tone', state.tone]])
      el(id).querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.value === value)))
    el('lab-tone').hidden = state.model !== 'sheets'
    el('lab-about').textContent = { sheets: tones[state.tone].about, first: 'One or two quadratic sheets per group, fitted to every depth through 2023, defaults included.', none: 'Reported locations only.' }[state.model]
    el<HTMLInputElement>('lab-slab').checked = state.slab
    el<HTMLInputElement>('lab-pins').checked = state.pins
    el<HTMLInputElement>('lab-bars').checked = state.bars
    const put = (id: string, v: number, text: string) => {
      const input = el<HTMLInputElement>(id)
      input.value = String(v)
      input.parentElement!.querySelector('output')!.textContent = text
    }
    put('lab-top', state.depth[0], state.depth[0] + ' km')
    put('lab-base', state.depth[1], state.depth[1] + ' km')
    put('lab-cut', state.cut, state.cut >= 100 ? 'off' : state.cut + '%')
    put('lab-stretch', state.stretch, state.stretch + '×')
    el<HTMLInputElement>('lab-months').value = String(state.months)
    const now = new Date(Date.UTC(2015, state.months - 1))
    el('lab-date').textContent = state.months >= total ? '2015–2025' : 'through ' + now.toLocaleDateString('en', { month: 'short', year: 'numeric', timeZone: 'UTC' })
    const t = tones[state.tone]
    const scale = state.model === 'sheets' && state.tone !== 'support'
      ? `<div class="scale"><span>0</span><i style="background:linear-gradient(90deg,${[0, 64, 128, 192, 255].map((i) => `rgb(${ramp[i].join(',')})`).join(',')})"></i><span>${t.max}+${t.unit}</span></div>`
      : state.model === 'sheets'
        ? '<span class="key" style="--c:#a884ff">Repeated sheet</span><span class="key" style="--c:#7f8b9b">Other sheet</span>'
        : state.model === 'first' ? '<span class="key" style="--c:#c5a8ff">Sheet 1</span><span class="key" style="--c:#63cdff">Sheet 2</span>' : ''
    el('lab-legend').innerHTML = scale +
      (state.model !== 'none' ? '<span class="key" style="--c:#5cf5c9">Crossing</span>' : '') +
      (state.slab ? '<span class="key" style="--c:#22a0b8">Slab2</span>' : '') +
      (state.pins ? '<span class="key dot" style="--c:#7888a0">Default depth</span>' : '')
  }
  function apply(next: Partial<State>, record = true) {
    const old = state
    state = { ...state, ...next }
    if (old.region !== state.region || !shown.length) {
      region = regions[state.region]
      cutAngle = Math.PI - region.yaw
      glide({ yaw: region.yaw - 1.1, tilt: 1.05, zoom: 0.8 })
      el('lab-name').textContent = region.name
      el('lab-look').textContent = region.look
      floor()
    }
    if (old.region !== state.region || old.model !== state.model || !shown.length) facts()
    if (old.region !== state.region || old.pins !== state.pins || old.bars !== state.bars || !shown.length) quakes()
    if (old.region !== state.region || old.tone !== state.tone || old.model !== state.model || old.slab !== state.slab || old === start) geometry()
    controls()
    redraw()
    if (record) moved(link(state))
  }
  function play(on: boolean) {
    clearInterval(timer)
    timer = 0
    el('lab-play').setAttribute('aria-label', on ? 'Pause sequence' : 'Play sequence')
    el('lab-play').innerHTML = icon(on ? '<path d="M7 4v12M13 4v12"/>' : '<path d="M6 4v12l10-6z"/>')
    if (!on) return
    if (state.months >= total) state = { ...state, months: 1 }
    timer = window.setInterval(() => {
      if (host.hidden || state.months >= total) return play(false)
      apply({ months: state.months + 1 }, false)
    }, 130)
  }

  host.querySelectorAll<HTMLButtonElement>('[data-region]').forEach((b) => (b.onclick = () => (play(false), apply({ ...defaults(b.dataset.region!), tone: state.tone, model: state.model, slab: state.slab }))))
  el('lab-model').querySelectorAll('button').forEach((b) => (b.onclick = () => apply({ model: b.dataset.value as Model })))
  el('lab-tone').querySelectorAll('button').forEach((b) => (b.onclick = () => apply({ tone: b.dataset.value as Tone })))
  el('lab-slab').onchange = (e) => apply({ slab: (e.target as HTMLInputElement).checked })
  el('lab-pins').onchange = (e) => apply({ pins: (e.target as HTMLInputElement).checked })
  el('lab-bars').onchange = (e) => apply({ bars: (e.target as HTMLInputElement).checked })
  const slide = (id: string, f: (v: number) => Partial<State>) => (el(id).oninput = (e) => apply(f(Number((e.target as HTMLInputElement).value))))
  slide('lab-top', (v) => ({ depth: [Math.min(v, state.depth[1] - 10), state.depth[1]] }))
  slide('lab-base', (v) => ({ depth: [state.depth[0], Math.max(v, state.depth[0] + 10)] }))
  slide('lab-cut', (cut) => ({ cut }))
  slide('lab-stretch', (stretch) => ({ stretch }))
  slide('lab-months', (months) => (play(false), { months }))
  el('lab-play').onclick = () => play(!timer)
  el('lab-home').onclick = () => {
    glide(camera)
    apply(defaults(state.region))
  }
  el('lab-share').onclick = async () => {
    const button = el('lab-share')
    try {
      await navigator.clipboard.writeText(location.href.split('#')[0] + link(state))
      button.textContent = 'Copied'
    } catch {
      button.textContent = 'Use the address bar'
    }
    setTimeout(() => (button.textContent = 'Copy link'), 1600)
  }

  const turn = (dx: number, dy: number) => {
    flight = undefined
    camera.yaw += dx
    camera.tilt = clamp(camera.tilt + dy, 0, Math.PI / 2)
    redraw()
  }
  const zoom = (k: number) => {
    flight = undefined
    camera.zoom = clamp(camera.zoom * k, 0.6, 8)
    redraw()
  }
  const tip = el('lab-tip')
  const pointers = new Map<number, PointerEvent>()
  const spread = () => {
    const [a, b] = [...pointers.values()]
    return Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY)
  }
  canvas.onpointerdown = (e) => {
    canvas.setPointerCapture(e.pointerId)
    pointers.set(e.pointerId, e)
    flight = undefined
    tip.hidden = true
  }
  canvas.onpointerup = canvas.onpointercancel = (e) => pointers.delete(e.pointerId)
  canvas.onpointerleave = () => (tip.hidden = true)
  canvas.onpointermove = (e) => {
    const old = pointers.get(e.pointerId)
    if (!old) return void (e.pointerType === 'mouse' && hover(e))
    const before = pointers.size === 2 ? spread() : 0
    pointers.set(e.pointerId, e)
    if (before) zoom(spread() / before)
    else turn(-(e.clientX - old.clientX) * 0.007, (e.clientY - old.clientY) * 0.007)
  }
  function hover(e: PointerEvent) {
    const [w, h] = [canvas.clientWidth, canvas.clientHeight]
    let best = 90,
      hit: (typeof shown)[number] | undefined
    const { cut, depth, months } = limits()
    for (const p of shown) {
      const [x, y, z] = p.at
      if (z < depth[0] || z > depth[1] || p.quake.month >= months[1] || x * Math.sin(cutAngle) + y * Math.cos(cutAngle) > cut) continue
      const s = project(matrix, p.at, state.stretch, w, h)
      if (!s) continue
      const d = (s[0] - e.offsetX) ** 2 + (s[1] - e.offsetY) ** 2
      if (d < best) [best, hit] = [d, p]
    }
    tip.hidden = !hit
    if (!hit) return
    const { quake, pin } = hit,
      error = quality.depth_error_km[events.indexOf(quake)]
    tip.textContent = `M${quake.mag.toFixed(1)} · ${quake.time.slice(0, 10)} · ${quake.depth} km${pin ? ' (default)' : error ? ` ± ${error}` : ''} · ${quake.place}`
    tip.style.left = Math.min(w - tip.offsetWidth - 10, e.offsetX + 12) + 'px'
    tip.style.top = Math.max(6, e.offsetY - tip.offsetHeight - 10) + 'px'
  }
  canvas.addEventListener('wheel', (e) => {
    e.preventDefault()
    zoom(Math.exp(-clamp(e.deltaY, -120, 120) * 0.002))
  }, { passive: false })
  canvas.onkeydown = (e) => {
    const move: Record<string, () => void> = {
      ArrowLeft: () => turn(-0.12, 0), ArrowRight: () => turn(0.12, 0), ArrowUp: () => turn(0, 0.08), ArrowDown: () => turn(0, -0.08),
      '+': () => zoom(1.25), '=': () => zoom(1.25), '-': () => zoom(0.8),
    }
    if (!move[e.key]) return
    e.preventDefault()
    move[e.key]()
  }
  new ResizeObserver(redraw).observe(canvas)
  apply({}, false)
  return { show: (s: State) => (play(false), apply(s, false)), stop: () => play(false) }
}
