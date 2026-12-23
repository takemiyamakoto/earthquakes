import { crossings, seamColor, sheetColors, supportXY } from './manifolds.ts'
import { Earth, loadTerrain, type View, type Scene } from './earth.ts'
import type { Overlay } from './overlays.ts'
import {
  band,
  clamp,
  colors,
  dot,
  formatCoordinate,
  frame,
  rad,
  wrap,
  xyz,
  type Feature,
  type Quake,
  type XYZ,
} from './catalog.ts'

export const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T
export const initial: View = { lat: 12, lon: 145, zoom: 1 }
export interface Layers {
  events: Quake[]
  plates: boolean
  features: Feature[]
  bend: boolean
  intersections: boolean
  selected?: Quake | Feature
  /** Fade the terrain and plot events at depth, including the far side. */
  glass?: boolean
  /** Colored cells below the graticule, then marks above it. */
  fill?: Overlay
  marks?: Overlay[]
}
type Hit = { x: number; y: number; item: Quake | Feature }
const tau = 2 * Math.PI
const grid: XYZ[][] = []
for (let lat = -75; lat <= 75; lat += 15) grid.push(Array.from({ length: 361 }, (_, i) => xyz(lat, i)))
for (let lon = 0; lon < 360; lon += 15)
  grid.push(Array.from({ length: 181 }, (_, i) => xyz(i - 90, lon)))

function sprite(color: string) {
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = 48
  const c = canvas.getContext('2d')!
  const glow = c.createRadialGradient(24, 24, 0, 24, 24, 24)
  glow.addColorStop(0, '#fff4c9')
  glow.addColorStop(0.13, color)
  glow.addColorStop(0.23, color + 'ee')
  glow.addColorStop(0.28, color + '64')
  glow.addColorStop(0.52, color + '25')
  glow.addColorStop(1, color + '00')
  c.fillStyle = glow
  c.fillRect(0, 0, 48, 48)
  return canvas
}
const sprites = colors.map(sprite)
const names: [string, number, number][] = [
  ['ASIA', 42, 100],
  ['AUSTRALIA', -24, 133],
  ['PACIFIC OCEAN', 15, -176],
  ['INDIAN OCEAN', -15, 83],
  ['AFRICA', 8, 20],
  ['EUROPE', 53, 22],
  ['ATLANTIC OCEAN', 17, -39],
  ['NORTH AMERICA', 49, -105],
  ['SOUTH AMERICA', -11, -54],
  ['ANTARCTICA', -80, 30],
]

export async function makeGlobe(layers: Layers, select: (v?: Feature | Quake) => void) {
  const canvas = $<HTMLCanvasElement>('globe')
  const terrain = $<HTMLCanvasElement>('terrain')
  const stars = $<HTMLCanvasElement>('stars')
  const ctx = canvas.getContext('2d')!
  const earth = new Earth()
  const [map, plates] = await Promise.all([
    loadTerrain(),
    fetch('./plates/PB2002_boundaries.json').then((r) => r.json()),
  ])
  earth.terrain = map
  const lines: XYZ[][] = plates.features.map((f: { geometry: { coordinates: [number, number][] } }) =>
    f.geometry.coordinates.map(([lon, lat]) => xyz(lat, lon)),
  )
  const traces = new WeakMap<Feature, [XYZ, XYZ][]>()
  function mapped(f: Feature) {
    if (!traces.has(f)) {
      const { unproject } = frame(f)
      traces.set(
        f,
        crossings(f).map(([a, b]) => [unproject(a[0], a[1]), unproject(b[0], b[1])]),
      )
    }
    return traces.get(f)!
  }
  const view: Scene = { ...initial, x: 0, y: 0, width: 0, height: 0, r: 1 }
  let baseRadius = 1,
    dpr = 1,
    animation = 0,
    queue = 0
  let hits: Hit[] = []
  let dragging = false
  const tooltip = $('tip')
  function draw(moving = false) {
    const { x, y, width, height, lat, lon } = view
    view.r = baseRadius * view.zoom
    const r = view.r
    earth.setCurvature(layers.bend ? layers.features : undefined)
    earth.draw(terrain.getContext('2d')!, view, moving, dpr)
    terrain.style.opacity = layers.glass ? '0.2' : ''
    ctx.clearRect(0, 0, width, height)
    const center = xyz(lat, lon)
    const east = xyz(0, lon + 90),
      north = xyz(lat + 90, lon)
    const X = (p: XYZ) => x + dot(p, east) * r
    const Y = (p: XYZ) => y - dot(p, north) * r
    const front = (p: XYZ) => dot(p, center) > 0
    function path(points: XYZ[]) {
      let pen = false,
        all = true
      for (const p of points) {
        if (!front(p)) {
          pen = false
          all = false
          continue
        }
        if (pen) ctx.lineTo(X(p), Y(p))
        else ctx.moveTo(X(p), Y(p))
        pen = true
      }
      return all
    }
    const pen = { ctx, X, Y, front, path, r }
    layers.fill?.(pen)
    ctx.beginPath()
    grid.forEach(path)
    ctx.lineWidth = 0.65
    ctx.strokeStyle = '#a1c3e32b'
    ctx.stroke()
    if (layers.plates) {
      ctx.beginPath()
      lines.forEach(path)
      ctx.lineWidth = 1.05
      ctx.strokeStyle = '#65dcedc0'
      ctx.setLineDash([4, 3])
      ctx.stroke()
      ctx.setLineDash([])
    }
    layers.marks?.forEach((mark) => mark(pen))
    const displays = [...layers.features]
    const selected = layers.selected
    if (selected && 'plane' in selected && !displays.includes(selected)) displays.push(selected)
    if (selected && 'plane' in selected) {
      const { unproject } = frame(selected)
      ctx.save()
      ctx.setLineDash([5, 4])
      ctx.lineWidth = 1.6
      selected.surface.sheets.forEach((sheet, i) => {
        ctx.beginPath()
        path(
          Array.from({ length: 97 }, (_, k) => {
            const angle = (tau * k) / 96
            return unproject(...supportXY(sheet, Math.cos(angle), Math.sin(angle)))
          }),
        )
        ctx.strokeStyle = sheetColors[i]
        ctx.stroke()
      })
      ctx.restore()
    }
    hits = []
    const size = clamp(Math.sqrt(r / 400), 0.85, 2.65)
    for (const event of layers.events) {
      const p = event.point
      const near = front(p)
      if (!near && !layers.glass) continue
      const deep = layers.glass ? 1 - event.depth / 6371 : 1
      const u = x + (X(p) - x) * deep,
        v = y + (Y(p) - y) * deep
      if (u < -30 || u > width + 30 || v < -30 || v > height + 30) continue
      const s = (4.1 + (event.mag - 4.8) ** 1.6 * 1.4) * size
      ctx.globalAlpha = near ? 1 : 0.22
      ctx.drawImage(sprites[band(event.depth)], u - s, v - s, 2 * s, 2 * s)
      if (!moving && near) hits.push({ x: u, y: v, item: event })
    }
    ctx.globalAlpha = 1
    if (layers.intersections) {
      ctx.save()
      ctx.lineCap = 'round'
      ctx.beginPath()
      for (const node of displays) {
        for (const [a, b] of mapped(node)) {
          if (!front(a) || !front(b)) continue
          const u = X(a),
            v = Y(a)
          ctx.moveTo(u, v)
          ctx.lineTo(X(b), Y(b))
          if (!moving) {
            const dx = X(b) - u,
              dy = Y(b) - v
            const n = Math.max(1, Math.ceil(Math.hypot(dx, dy) / 7))
            for (let j = 0; j <= n; j++)
              hits.push({ x: u + (j * dx) / n, y: v + (j * dy) / n, item: node })
          }
        }
      }
      ctx.strokeStyle = '#04292bd9'
      ctx.lineWidth = 4.5
      ctx.stroke()
      ctx.strokeStyle = seamColor
      ctx.lineWidth = 2.3
      ctx.stroke()
      ctx.restore()
    }
    if (view.zoom < 2.6 && width > 460) {
      ctx.save()
      ctx.textAlign = 'center'
      ctx.letterSpacing = '2.1px'
      ctx.font = '500 10px Geist'
      ctx.shadowColor = '#000'
      ctx.shadowBlur = 4
      ctx.fillStyle = '#d9e6f5a0'
      for (const [name, a, b] of names) {
        const p = xyz(a, b)
        if (dot(p, center) > 0.49) ctx.fillText(name, X(p), Y(p))
      }
      ctx.restore()
    }
    for (const f of displays) {
      if (!front(f.point) || (!layers.bend && f !== selected)) continue
      const u = X(f.point),
        v = Y(f.point)
      ctx.beginPath()
      ctx.moveTo(u, v - 5)
      ctx.lineTo(u + 5, v)
      ctx.lineTo(u, v + 5)
      ctx.lineTo(u - 5, v)
      ctx.closePath()
      ctx.lineWidth = 1.6
      ctx.strokeStyle = '#ebdbff'
      ctx.fillStyle = '#7248c2'
      ctx.fill()
      ctx.stroke()
      hits.push({ x: u, y: v, item: f })
    }
    if (selected && front(selected.point)) {
      ctx.beginPath()
      ctx.arc(X(selected.point), Y(selected.point), 11, 0, tau)
      ctx.lineWidth = 1.5
      ctx.strokeStyle = 'white'
      ctx.stroke()
    }
    $('coords').textContent = formatCoordinate(lat, lon)
  }
  function resize() {
    const width = canvas.clientWidth,
      height = canvas.clientHeight
    const mobile = width <= 760
    // On a phone the forecast panel covers more of the globe than the timeline.
    const below = mobile && document.body.classList.contains('live') ? '#live' : '.timeline'
    const free = document.querySelector(below)!.getBoundingClientRect().top - canvas.getBoundingClientRect().top
    const left = mobile ? 0 : $('controls').getBoundingClientRect().right
    const gap = mobile ? 0 : Math.min((width - left) * 0.19, 145)
    const top = mobile ? 62 : 0
    baseRadius = Math.max(
      60,
      Math.min((free - top) * 0.465, (width - left - gap) * (mobile ? 0.474 : 0.48)),
    )
    Object.assign(view, { width, height, x: (width + left - gap) / 2, y: (free + top) / 2 })
    dpr = Math.min(window.devicePixelRatio, 2)
    for (const layer of [canvas, terrain, stars]) {
      layer.width = width * dpr
      layer.height = height * dpr
      layer.getContext('2d')!.scale(dpr, dpr)
    }
    earth.key = ''
    const bg = stars.getContext('2d')!
    let seed = 77
    const next = () => (seed = (seed * 16807) % 2147483647) / 2147483647
    for (let i = 0; i < (width * height) / 1000; i++) {
      const s = next() ** 3
      bg.fillStyle = 'rgba(173,208,255,' + (0.08 + s * 0.54) + ')'
      bg.beginPath()
      bg.arc(next() * width, next() * height, 0.25 + s * 0.57, 0, tau)
      bg.fill()
    }
    draw()
  }
  resize()
  new ResizeObserver(resize).observe(canvas)
  function go(v: View) {
    cancelAnimationFrame(animation)
    const from = { ...view },
      start = performance.now()
    const duration = matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 480
    tooltip.hidden = true
    function move(t: number) {
      const k = duration ? 1 - (1 - clamp((t - start) / duration, 0, 1)) ** 3 : 1
      view.lon = wrap(from.lon + wrap(v.lon - from.lon) * k)
      view.lat = from.lat + (v.lat - from.lat) * k
      view.zoom = from.zoom + (v.zoom - from.zoom) * k
      draw(k < 1)
      if (k < 1) animation = requestAnimationFrame(move)
    }
    animation = requestAnimationFrame(move)
  }
  let timer = 0
  function refresh() {
    cancelAnimationFrame(animation)
    tooltip.hidden = true
    if (!queue)
      queue = requestAnimationFrame(() => {
        queue = 0
        draw(true)
      })
    clearTimeout(timer)
    timer = window.setTimeout(() => draw(), 120)
  }
  function zoom(k: number) {
    view.zoom = clamp(view.zoom * k, 0.75, 14)
    refresh()
  }
  canvas.onwheel = (e) => {
    e.preventDefault()
    zoom(Math.exp(-clamp(e.deltaY, -120, 120) * 0.0025))
  }
  canvas.onkeydown = (e) => {
    const step = 10 / view.zoom
    switch (e.key) {
      case 'ArrowLeft':
        view.lon = wrap(view.lon - step)
        break
      case 'ArrowRight':
        view.lon = wrap(view.lon + step)
        break
      case 'ArrowUp':
        view.lat = clamp(view.lat + step, -90, 90)
        break
      case 'ArrowDown':
        view.lat = clamp(view.lat - step, -90, 90)
        break
      case '+':
      case '=':
        zoom(1.35)
        return
      case '-':
        zoom(0.74)
        return
      case 'Enter':
        $('section').click()
        return
      default:
        return
    }
    e.preventDefault()
    refresh()
  }
  function hit(x: number, y: number) {
    let min = 100,
      best: Quake | Feature | undefined
    for (const p of hits) {
      const d = (p.x - x) ** 2 + (p.y - y) ** 2
      if ('plane' in p.item && d < 60) return p.item
      if (d < min) {
        min = d
        best = p.item
      }
    }
    return best
  }
  const pointers = new Map<number, PointerEvent>()
  let moved = 0
  function distance() {
    const [a, b] = [...pointers.values()]
    return Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY)
  }
  canvas.onpointerdown = (e) => {
    canvas.setPointerCapture(e.pointerId)
    pointers.set(e.pointerId, e)
    dragging = true
    moved = pointers.size === 1 ? 0 : 10
    tooltip.hidden = true
  }
  canvas.onpointermove = (e) => {
    const old = pointers.get(e.pointerId)
    if (!old) {
      if (dragging || e.pointerType !== 'mouse') return
      const target = hit(e.offsetX, e.offsetY)
      canvas.style.cursor = target ? 'pointer' : 'grab'
      tooltip.hidden = !target
      if (!target) return
      tooltip.textContent =
        'plane' in target
          ? 'Group ' +
            target.id +
            ' · ' +
            (target.surface.sheets.length === 2 ? '2 sheets' : '1 sheet') +
            (crossings(target).length ? ' · intersection' : '')
          : 'M' + target.mag.toFixed(1) + ' · ' + target.depth + ' km · ' + target.place
      tooltip.style.left = Math.min(view.width - tooltip.offsetWidth - 12, e.offsetX + 14) + 'px'
      tooltip.style.top = Math.max(6, e.offsetY - tooltip.offsetHeight - 12) + 'px'
      return
    }
    const prev = pointers.size === 2 ? distance() : 0
    pointers.set(e.pointerId, e)
    if (prev) {
      zoom(distance() / prev)
      return
    }
    const dx = e.clientX - old.clientX,
      dy = e.clientY - old.clientY
    moved += Math.hypot(dx, dy)
    if (moved < 3) return
    canvas.style.cursor = 'grabbing'
    view.lon = wrap(view.lon - dx / (view.r * rad * Math.max(0.3, Math.cos(view.lat * rad))))
    view.lat = clamp(view.lat + dy / (view.r * rad), -90, 90)
    refresh()
  }
  function end(e: PointerEvent) {
    pointers.delete(e.pointerId)
    dragging = pointers.size > 0
    if (!dragging) canvas.style.cursor = 'grab'
    if (e.type === 'pointerup' && moved < 3) select(hit(e.offsetX, e.offsetY))
  }
  canvas.onpointerup = canvas.onpointercancel = end
  canvas.onpointerleave = () => (tooltip.hidden = true)
  return { view, go, zoom, draw, resize }
}
