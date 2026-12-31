import { camera, carry, centerOn, closeZoom, coverage, detailAt, inward, maxZoom, midDepth, minZoom, overhead, pan, underPointer, type Angles } from './subsurface.ts'
import { dragTurn, scrollZoom, twoFingers, webkitGesture } from './globe-gesture.ts'
import { rocks, comparison, scale, type LocalSurface } from './rock.ts'
import type { SlabMesh } from './slabs.ts'
import { onEarth } from './ellipsoid.ts'
import { crossings, seamColor, sheetColors, supportXY } from './manifolds.ts'
import { Earth, loadTerrain, type View, type Scene } from './earth.ts'
import type { Overlay } from './overlays.ts'
import { drawOutcomes, type BacktestLayer, type OutcomeMark } from './backtest-layer.ts'
import { above, beam, core, liveColor, Pulses, type Live } from './pulses.ts'
import { alertColor, inZone, type Box, type Raised, type Sparks } from './signals.ts'
import { ago } from './realtime.ts'
import { dots, sky, type Veil } from './sphere.ts'
import { shells, type Shown, type Volume } from './shells.ts'
import { cutting, density, levels, local, removed, site, strike, type Spot } from './voxels.ts'
import { sunlight } from './sun.ts'
import {
  band,
  clamp,
  colors,
  dot,
  formatCoordinate,
  frame,
  R,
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
  onView?: (view: Scene, moving: boolean) => void
  learned?: boolean
  cloud?: Float32Array
  /** One shell as a mesh, for browsers that can't draw the volume. */
  surface?: LocalSurface
  volume?: Volume
  shown?: Shown
  /** How much of the near side to cut away, from 0 to 1. */
  cut?: number
  comparison?: SlabMesh
  forecast?: Overlay
  backtest?: BacktestLayer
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
  /** Recent earthquakes, which pulse above everything else. */
  live?: Live[]
  /** Shade the half of Earth where it is night now. */
  daylight?: boolean
  /** Places where the forecast stands out, with the picked one by cell. */
  raised?: Raised[]
  picked?: number
  raisedColor?: string
  /** Random draws from the forecast. */
  sparks?: Sparks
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

export async function makeGlobe(layers: Layers, events: Quake[], select: (v?: Feature | Quake) => void, choose: (v: Raised) => void) {
  const canvas = $<HTMLCanvasElement>('globe')
  let terrain = $<HTMLCanvasElement>('terrain')
  const stars = $<HTMLCanvasElement>('stars')
  const under = $<HTMLCanvasElement>('lines')
  const catalog = $<HTMLCanvasElement>('dots')
  const over = $<HTMLCanvasElement>('pulses')
  const ctx = canvas.getContext('2d')!
  const low = under.getContext('2d')!
  const [relief, plates] = await Promise.all([
    fetch('./earth/elevation.png').then(async (r) => createImageBitmap(await r.blob(), { colorSpaceConversion: 'none' })),
    fetch('./plates/PB2002_boundaries.json').then((r) => r.json()),
  ])
  let sprites: HTMLCanvasElement[] = []
  let gpu: { sky: ReturnType<typeof sky>; dots: ReturnType<typeof dots> } | undefined
  let solid: ReturnType<typeof shells> | undefined
  const earth = new Earth()
  try {
    gpu = { sky: sky(terrain, relief, () => draw()), dots: dots(catalog, events, () => draw()) }
  } catch (error) {
    // The software renderer needs a canvas that never held a WebGL context.
    console.info('Drawing the globe without WebGL 2.', error)
    const fresh = terrain.cloneNode() as HTMLCanvasElement
    terrain.replaceWith(fresh)
    terrain = fresh
    earth.terrain = await loadTerrain()
    sprites = colors.map(sprite)
  }
  try {
    if (gpu) solid = shells()
  } catch (error) {
    console.info('Drawing the learned volume as one shell.', error)
  }
  document.body.classList.toggle('software', !gpu)
  const pulses = new Pulses()
  const rock = rocks()
  // Where the map center belongs on the page. Up there does not pass through
  // Earth's center, so view.x and view.y differ from this by up to 21 km.
  let across = 0,
    middle = 0
  const both = () => Boolean(layers.glass && !layers.backtest)
  // The replay scores epicenters. When tilted, show the reported depth
  // without changing the outcome or the event's assigned forecast cell.
  const depths = () => (layers.backtest ? view.tilt > 0 : Boolean(layers.learned || layers.glass))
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
  const view: Scene = { ...initial, depth: midDepth, tilt: 0, turn: 0, x: 0, y: 0, width: 0, height: 0, r: 1 }
  let baseRadius = 1,
    dpr = 1
  let hits: Hit[] = []
  let dragging = false
  const tooltip = $('tip')
  const calm = matchMedia('(prefers-reduced-motion: reduce)')
  let axes: [XYZ, XYZ, XYZ] = [xyz(0, 90), xyz(90, 0), xyz(0, 0)]
  let veil: Veil | undefined
  let manual: Angles | undefined
  const pointers = new Map<number, PointerEvent>()
  let pair: ReturnType<typeof twoFingers> | undefined
  let nativeGesture: ReturnType<typeof webkitGesture> | undefined
  let pairMoved = false, orbiting = false
  let busyUntil = 0
  /** A point held at a position on the page while the view changes around it.
   * Without a depth of its own it stands for the column below a place. */
  interface Anchor extends Partial<Spot> {
    point: XYZ
    x: number
    y: number
    zoom: number
    /** What `inward` left of the offset when a zoom began above the 3D view. */
    share?: number
    turning?: boolean
  }
  let anchor: Anchor | undefined
  let zoomedAt = 0
  // What dragging does in 3D. Shift or the right button does the other.
  let mode: 'turn' | 'move' = 'turn'
  let leveling = false
  let detail = 0,
    reveal = 0,
    rulerX = 0
  const dotScale = () => (1 - detail) * clamp(Math.sqrt(view.r / 465), 0.74, 2.65) + detail * 1.05
  /** Logs of the densities that count as solid and as visible at all. */
  const solidity = () => {
    const shown = layers.shown ?? 'all'
    return shown === 'all' ? [Math.log10(levels[1]), Math.log10(levels[0])] : [Math.log10(levels[shown]), Math.log10(levels[shown])]
  }
  /** The shell or hypocenter drawn at a position on the page. */
  function found(x: number, y: number): Spot | undefined {
    if (veil && veil.opacity > 0.3) {
      const [solid, faint] = solidity()
      const spot = strike(veil.volume, axes, (x - view.x) / view.r, (view.y - y) / view.r, solid, faint, veil.cut)
      if (spot) return spot
    }
    if (!detail || !depths()) return
    const item = hit(x, y)
    if (item && 'depth' in item) return { point: item.point, depth: clamp(item.depth, 0, 700) }
  }
  /** Hold what is under the pointer. A zoom that starts from the overview
   * follows the whole column, because its structure is not in view yet. */
  function anchorAt(x: number, y: number, zooming = false) {
    const dx = (x - across) / view.r,
      dy = (y - middle) / view.r
    const layer = detail * view.depth
    const spot = found(x, y)
    const early = zooming && detail < 1
    const share = early ? inward(dx, dy, view.tilt, detail) : undefined
    const at = { x, y, zoom: view.zoom, share }
    const point = spot?.point ?? underPointer(dx, dy, axes, view, layer)
    if (point) anchor = { ...at, point, depth: spot?.depth ?? (early ? undefined : layer) }
    else {
      // Close to the horizon only the ground is left.
      const ground = underPointer(dx, dy, axes, view)
      anchor = ground && { ...at, point: ground, depth: 0 }
    }
  }
  /** Hold the middle of the view, at the depth of the structure seen there. */
  function anchorCenter(zooming = false) {
    const point = xyz(view.lat, view.lon)
    if (veil && veil.opacity > 0.3) {
      // Once the view is aimed inside a shell, keep it there. Picking again
      // after each turn would walk toward whichever side is nearest.
      const p = point.map((v) => v * (1 - view.depth / R)) as XYZ
      if (density(veil.volume, local(p, site(veil.volume.center))) > solidity()[1] - 0.3)
        return void (anchor = { point, depth: view.depth, x: across, y: middle, zoom: view.zoom })
    }
    anchorAt(across, middle, zooming)
  }
  const compass = $('orient').querySelector('svg')!
  let buttonBox: Box | undefined
  let phoneBars: Box[] = []
  const tilt = $<HTMLInputElement>('tilt')
  const turn = $<HTMLInputElement>('turn')
  const touchHint = $('touch-hint')
  let day = 0
  // Plate boundaries draw themselves once, as the globe arrives.
  let drawn = 1
  // A replay moves this clock through the past week. Everything live reads it.
  let replay: { from: number; to: number; start: number; time: number; step: (clock: number) => void; done: () => void } | undefined
  let clock = Date.now()
  function paint(moving = false) {
    const backtest = layers.backtest
    const { width, height, zoom } = view
    detail = layers.learned ? detailAt(zoom) : 0
    // Move continuously from overhead to an oblique view. When the reader
    // sets the angles, keep them until zooming back out to the whole Earth.
    if (zoom <= overhead) {
      manual = undefined
      view.depth = midDepth
    }
    const weight = layers.learned ? clamp((zoom - overhead) / (closeZoom - overhead), 0, 1) : 0
    view.tilt = manual ? manual.tilt * weight : 65 * detail
    view.turn = manual ? manual.turn * weight : -28 * detail
    const r = view.r = baseRadius * zoom
    if (anchor) {
      // Magnify about the anchor in all three dimensions, so that the view
      // ends up aimed at its depth and then turns about it.
      if (anchor.depth !== undefined) view.depth = clamp(anchor.depth + ((view.depth - anchor.depth) * anchor.zoom) / zoom, 0, 700)
      anchor.zoom = zoom
      const dx = (anchor.x - across) / r,
        dy = (anchor.y - middle) / r
      const share = anchor.share ? Math.min(1, inward(dx, dy, view.tilt, detail) / anchor.share) : 1
      const next = centerOn(anchor.point, anchor.depth ?? detail * view.depth, dx * share, dy * share, view)
      if (next) Object.assign(view, next)
      else anchor = undefined
    }
    const { lat, lon } = view
    const center = xyz(lat, lon)
    axes = camera(view)
    view.axes = view.tilt || view.turn ? axes : undefined
    const [east, north, eye] = axes
    const focus = onEarth(center, view.depth)
    const x = view.x = across - r * dot(focus, east)
    const y = view.y = middle + r * dot(focus, north)
    const bearing = Math.atan2(Math.sin(view.turn * rad), Math.cos(view.turn * rad) * Math.cos(view.tilt * rad))
    compass.style.transform = `rotate(${bearing}rad)`
    if (weight === 1) {
      tilt.value = String(view.tilt)
      turn.value = String(view.turn)
      $('tilt-value').textContent = tilt.value + '°'
      $('turn-value').textContent = turn.value + '°'
      if (orbiting) {
        touchHint.hidden = false
        touchHint.textContent = `Tilt ${tilt.value}° · Turn ${turn.value}°`
      }
    }
    $('spin').hidden = !!detail || !gpu || calm.matches
    layers.onView?.(view, moving)
    const heat = layers.bend ? layers.features : undefined
    if (gpu) gpu.sky.draw(view, dpr, sunlight(calm.matches ? Date.now() : clock), day, heat)
    else {
      earth.setCurvature(heat)
      earth.draw(terrain.getContext('2d')!, view, moving, dpr)
    }
    terrain.style.opacity = both() ? '0.2' : ''
    ctx.clearRect(0, 0, width, height)
    low.clearRect(0, 0, width, height)
    const X = (p: XYZ) => x + dot(onEarth(p), east) * r
    const Y = (p: XYZ) => y - dot(onEarth(p), north) * r
    const front = (p: XYZ) => dot(p, eye) > 0
    const trace = (ctx: CanvasRenderingContext2D) => (points: XYZ[]) => {
      let pen = false,
        all = true
      for (const p of points) {
        if (!front(p)) {
          pen = false
          all = false
          continue
        }
        const q = onEarth(p)
        const u = x + dot(q, east) * r,
          v = y - dot(q, north) * r
        if (pen) ctx.lineTo(u, v)
        else ctx.moveTo(u, v)
        pen = true
      }
      return all
    }
    const path = trace(ctx),
      line = trace(low)
    const pen = { ctx: low, X, Y, front, path: line, r }
    const mesh = layers.volume ?? layers.surface
    const spot = layers.volume && site(layers.volume.center)
    const cut = spot && cutting(layers.cut ?? 0, view.turn, center, spot)
    const opacity = mesh ? reveal * detail * coverage(dot(center, mesh.center)) : 0
    const shown = layers.shown ?? 'all'
    veil = layers.volume && opacity ? { volume: layers.volume, axes, shown, cut, opacity } : undefined
    if (layers.learned && layers.cloud) rock.distant(low, view, axes, layers.cloud, moving, opacity, mesh)
    if (backtest) backtest.overlay(pen)
    else layers.forecast?.(pen)
    layers.fill?.(pen)
    low.beginPath()
    grid.forEach(line)
    low.lineWidth = 0.65
    low.strokeStyle = '#a1c3e322'
    low.stroke()
    if (layers.plates) {
      low.beginPath()
      if (drawn === 1) lines.forEach(line)
      else for (const points of lines) line(points.slice(0, Math.ceil(points.length * drawn)))
      low.lineWidth = 1.05
      low.strokeStyle = '#9bc0d4b0'
      low.setLineDash([4, 3])
      low.stroke()
      low.setLineDash([])
    }
    if (veil && solid) {
      solid.draw(low, view, axes, veil.volume, shown, cut, moving, opacity)
      // Plate boundaries lie on the ground, above everything drawn below it.
      if (layers.plates) {
        low.beginPath()
        lines.forEach(line)
        low.strokeStyle = `rgba(190, 222, 238, ${0.55 * opacity})`
        low.setLineDash([4, 3])
        low.stroke()
        low.setLineDash([])
      }
    } else if (layers.surface && opacity) rock.local(low, view, axes, layers.surface, moving, opacity)
    if (layers.comparison) comparison(pen, layers.comparison)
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
    const size = dotScale()
    const outcomes: OutcomeMark[] = []
    if (catalog.hidden !== Boolean(backtest)) {
      catalog.hidden = Boolean(backtest)
      tooltip.hidden = true
      over.getContext('2d')!.clearRect(0, 0, width, height)
    }
    if (!backtest) gpu?.dots.draw(view, dpr, size, both(), depths(), veil)
    // The GPU draws the dots. Here they only need to be found by the pointer.
    for (const event of gpu && moving && !backtest ? [] : layers.events) {
      const p = event.point
      const near = front(p)
      if (!near && !both()) continue
      const q = onEarth(p, depths() ? event.depth : 0)
      const u = x + dot(q, east) * r,
        v = y - dot(q, north) * r
      if (u < -30 || u > width + 30 || v < -30 || v > height + 30) continue
      if (veil?.cut && removed(p, spot!, veil.cut)) continue
      if (backtest) {
        const hit = backtest.outcomes.get(event)
        if (hit === undefined) continue
        outcomes.push({ x: u, y: v, mag: event.mag, hit })
      } else if (!gpu) {
        const s = (4.1 + (event.mag - 4.8) ** 1.6 * 1.4) * size
        ctx.globalAlpha = near ? 1 - 0.26 * detail : 0.22
        ctx.drawImage(sprites[band(event.depth)], u - s, v - s, 2 * s, 2 * s)
      }
      if (!moving && near) hits.push({ x: u, y: v, item: event })
    }
    ctx.globalAlpha = 1
    if (backtest) drawOutcomes(ctx, outcomes, size)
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
      ctx.font = '500 10px Sora, system-ui, sans-serif'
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
      const q = onEarth(selected.point, depths() && 'depth' in selected ? selected.depth : 0)
      const a = X(selected.point),
        b = Y(selected.point)
      const u = x + dot(q, east) * r,
        v = y - dot(q, north) * r
      // Connect the selected hypocenter to its epicenter, at the same
      // projected depth as the catalog dot and the fitted surface.
      if (detail && Math.hypot(u - a, v - b) > 16) {
        ctx.save()
        ctx.beginPath()
        ctx.arc(a, b, 3, 0, tau)
        ctx.fillStyle = 'white'
        ctx.fill()
        ctx.beginPath()
        ctx.moveTo(a, b)
        ctx.lineTo(u, v)
        ctx.setLineDash([3, 3])
        ctx.lineWidth = 1.5
        ctx.strokeStyle = 'white'
        ctx.stroke()
        ctx.restore()
      }
      ctx.beginPath()
      ctx.arc(u, v, 11, 0, tau)
      ctx.lineWidth = 1.5
      ctx.strokeStyle = 'white'
      ctx.stroke()
    }
    pulses.reserved = buttonBox ? [buttonBox] : []
    if (detail) {
      // On phones leave room for the folded forecast, the touch hint
      // and the timeline when the globe turns underneath them.
      pulses.reserved.push(...phoneBars)
      const ruler = scale(ctx, view, axes, rulerX)
      if (ruler) pulses.reserved.push(ruler)
    }
    if ((moving || dragging) && anchor?.turning) drawPivot(anchor.depth)
    $('coords').textContent = formatCoordinate(lat, lon) + (weight === 1 ? `  ${Math.round(view.depth)} km deep` : '')
    // The buttons change with the 3D view, and labels keep clear of them.
    if (near !== (weight === 1)) {
      near = weight === 1
      measureButtons()
    }
  }
  /** Mark the point that the view turns about, and say how deep it is. */
  function drawPivot(depth?: number) {
    ctx.save()
    ctx.translate(across, middle)
    ctx.beginPath()
    ctx.arc(0, 0, 9, 0, tau)
    for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      ctx.moveTo(5 * a, 5 * b)
      ctx.lineTo(14 * a, 14 * b)
    }
    for (const [width, color] of [[4, '#04101dc0'], [1.5, '#ffffff']] as const) {
      ctx.lineWidth = width
      ctx.strokeStyle = color
      ctx.stroke()
    }
    if (depth !== undefined) {
      ctx.font = '11px Plex'
      ctx.textBaseline = 'middle'
      ctx.lineJoin = 'round'
      ctx.lineWidth = 3
      ctx.strokeStyle = '#04101dd9'
      ctx.fillStyle = '#ffffff'
      const text = Math.round(depth) + ' km'
      ctx.strokeText(text, 20, 0)
      ctx.fillText(text, 20, 0)
    }
    ctx.restore()
  }
  /** Position inside <main>, ignoring transforms, so panels may slide in. */
  function edge(el: HTMLElement, side: 'offsetLeft' | 'offsetTop') {
    let n = 0
    for (let e: HTMLElement | null = el; e && e.tagName !== 'MAIN'; e = e.offsetParent as HTMLElement | null) n += e[side]
    return n
  }
  let near = false
  // Keep globe labels clear of the zoom buttons, especially on narrow phones.
  function measureButtons() {
    const buttons = document.querySelector<HTMLElement>('.map-buttons')!
    buttonBox = buttons.offsetWidth
      ? [edge(buttons, 'offsetLeft'), edge(buttons, 'offsetTop'), buttons.offsetWidth, buttons.offsetHeight]
      : undefined
  }
  function resize() {
    anchor = undefined
    const width = canvas.clientWidth,
      height = canvas.clientHeight
    const mobile = width <= 760
    const below = $('daily-time').hidden ? '.timeline' : '#daily-time'
    const free = edge(document.querySelector<HTMLElement>(below)!, 'offsetTop')
    measureButtons()
    // Short landscape layouts fold the controls into one row and hide the hint.
    phoneBars = mobile
      ? [[0, 0, width, buttonBox ? 110 : 62], [0, free - (buttonBox ? 86 : 32), width, height]]
      : []
    const left = mobile ? 0 : edge($('controls'), 'offsetLeft') + $('controls').offsetWidth
    // Center between the columns where both are open.
    const gap = mobile ? 0 : width > 1080 ? 290 + $('controls').parentElement!.parentElement!.offsetLeft : Math.min((width - left) * 0.19, 145)
    const narrowTest = layers.backtest && mobile && width < 520
    const top = mobile ? (narrowTest ? 100 : 62) : 0
    baseRadius = Math.max(
      60,
      Math.min((free - top - (narrowTest ? 36 : 0)) * (mobile ? 0.465 : 0.43), (width - left - gap) * (mobile ? 0.474 : 0.445)),
    )
    middle = (free + top - (narrowTest ? 36 : 0)) / 2
    across = (width + left - gap) / 2
    Object.assign(view, { width, height })
    rulerX = Math.max(left + 55, across - baseRadius)
    // The dial needs space around the globe, which phones don't have.
    pulses.left = left
    pulses.right = width > 1080 ? width - 290 - $('controls').parentElement!.parentElement!.offsetLeft : width
    pulses.room = mobile ? 0 : Math.min((free - top) / 2 - baseRadius - 6, 46)
    dpr = Math.min(window.devicePixelRatio, 2)
    for (const layer of [canvas, terrain, stars, under, over, catalog]) {
      layer.width = width * dpr
      layer.height = height * dpr
    }
    for (const flat of [ctx, low, over.getContext('2d')!]) flat.scale(dpr, dpr)
    if (!gpu) {
      terrain.getContext('2d')!.scale(dpr, dpr)
      earth.key = ''
      const bg = stars.getContext('2d')!
      bg.scale(dpr, dpr)
      let seed = 77
      const next = () => (seed = (seed * 16807) % 2147483647) / 2147483647
      for (let i = 0; i < (width * height) / 1000; i++) {
        const s = next() ** 3
        bg.fillStyle = 'rgba(173,208,255,' + (0.08 + s * 0.54) + ')'
        bg.beginPath()
        bg.arc(next() * width, next() * height, 0.25 + s * 0.57, 0, tau)
        bg.fill()
      }
    }
    paint()
    wake()
  }

  // Everything that moves shares one loop, which stops when nothing does.
  let loop = 0,
    last = 0,
    dirty = true,
    settled = false,
    movedAt = 0,
    beat = 0,
    aim = view.zoom
  let flight: { from: Required<View>; to: Required<View>; start: number; time: number } | undefined
  const drift = { lat: 0, lon: 0 } // Degrees per millisecond after a flick.
  let spinning = false,
    hovering = false
  const dialog = document.querySelector('dialog')!

  function advance(now: number, dt: number) {
    const { lat, lon, zoom, depth } = view
    if (flight) {
      const { from, to, start, time } = flight
      const t = time ? clamp((now - start) / time, 0, 1) : 1
      const k = t < 0.5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2
      view.lon = wrap(from.lon + wrap(to.lon - from.lon) * k)
      view.lat = from.lat + (to.lat - from.lat) * k
      view.depth = from.depth + (to.depth - from.depth) * k
      // Pull back on the way, more for a longer trip at closer range.
      const far = Math.hypot(wrap(to.lon - from.lon), to.lat - from.lat) / 180
      const lift = Math.min(0.55, far * Math.max(0, Math.min(from.zoom, to.zoom) - 0.9))
      view.zoom = from.zoom ** (1 - k) * to.zoom ** k * (1 - lift * Math.sin(Math.PI * k))
      aim = view.zoom
      if (t === 1) flight = undefined
    } else {
      if (Math.abs(aim / view.zoom - 1) > 0.001) view.zoom *= (aim / view.zoom) ** (calm.matches ? 1 : 1 - Math.exp(-dt / 85))
      else view.zoom = aim
      if (!dragging && (drift.lat || drift.lon)) {
        view.lon = wrap(view.lon + drift.lon * dt)
        view.lat = clamp(view.lat + drift.lat * dt, -90, 90)
        const fade = Math.exp(-dt / 330)
        drift.lon *= fade
        drift.lat *= fade
        if (Math.hypot(drift.lon, drift.lat) * view.zoom < 0.0015) drift.lat = drift.lon = 0
      }
      if (turning()) view.lon = wrap(view.lon - 0.0024 * dt)
    }
    let swung = false
    if (leveling && manual) {
      const [yaw, pitch] = [wrap(-28 * detail - manual.turn), 65 * detail - manual.tilt]
      swung = true
      if (calm.matches || Math.hypot(yaw, pitch) < 0.1) manual = undefined
      else {
        const k = 1 - Math.exp(-dt / 110)
        turnBy(yaw * k, pitch * k)
      }
    } else leveling = false
    if (drawn < 1) {
      drawn = Math.min(1, drawn + dt / 2100)
      dirty = true
    }
    clock = Date.now()
    if (replay) {
      const t = clamp((now - replay.start) / replay.time, 0, 1)
      clock = replay.from + (replay.to - replay.from) * t
      replay.step(clock)
      dirty = true
      if (t === 1) finish()
    }
    const shape = layers.volume ?? layers.surface
    if (!shape || !layers.learned) reveal = 0
    else if (reveal < 1) {
      reveal = calm.matches ? 1 : Math.min(1, reveal + dt / 240)
      dirty = true
    }
    const want = layers.daylight && gpu ? 1 : 0
    if (day !== want) {
      day = calm.matches ? want : clamp(day + (Math.sign(want - day) * dt) / 500, 0, 1)
      dirty = true
    }
    return swung || lat !== view.lat || lon !== view.lon || zoom !== view.zoom || depth !== view.depth
  }
  const turning = () => spinning && !hovering && !dragging && !layers.selected && !dialog.open
  function tick(now: number) {
    loop = 0
    updatePair()
    const dt = clamp(now - last, 0, 50)
    last = now
    const moved = advance(now, dt)
    if (moved) {
      movedAt = now
      settled = false
      tooltip.hidden = true
    }
    const flaring = !layers.backtest && Boolean(gpu?.dots.busy())
    if (moved || dirty) {
      const busy = moved || dragging || now < busyUntil || Boolean(replay) || Boolean((layers.volume ?? layers.surface) && layers.learned && reveal < 1)
      paint(busy)
      dirty = false
      // A still frame has full detail and can be pointed at.
      settled = !busy
    } else if (!settled && now - movedAt > 120) {
      paint()
      settled = true
    } else if (flaring) gpu!.dots.draw(view, dpr, dotScale(), both(), depths(), veil)
    pulses.live = layers.live ?? []
    pulses.raised = layers.raised ?? []
    pulses.picked = layers.picked ?? -1
    pulses.raisedColor = layers.raisedColor ?? alertColor
    pulses.sparks = layers.sparks
    pulses.replaying = Boolean(replay)
    const beating = !layers.backtest && pulses.active(now, clock, calm.matches)
    // Pulses are slow, so half the frames are enough while the globe rests.
    if (!layers.backtest && (moved || !beating || now - beat > 30)) {
      beat = now
      pulses.draw(over.getContext('2d')!, view, axes, dotScale(), now, clock, calm.matches)
    }
    if (moved || !settled || flaring || beating || replay || turning() || dragging) wake()
  }
  function finish() {
    const { done } = replay!
    replay = undefined
    clock = Date.now()
    dirty = true
    done()
  }
  function wake() {
    if (!loop) loop = requestAnimationFrame(tick)
  }
  function draw() {
    if (gpu && !layers.backtest) {
      const added = gpu.dots.show(layers.events, calm.matches, spread())
      // Name the largest as playback or a filter reaches them.
      if (added.length < 1500 && !calm.matches)
        for (const e of added) if (e.mag >= 7.8) pulses.ripple(e.point, colors[band(e.depth)], 74, `M${e.mag.toFixed(1)} · ${e.time.slice(0, 4)}`)
    }
    dirty = true
    wake()
  }
  let first = true
  function spread() {
    if (!layers.events.length) return 0.2
    const seconds = first ? 2.1 : 0.2
    first = false
    return seconds
  }
  resize()
  new ResizeObserver(resize).observe(canvas)
  // Canvas text needs measuring again if the first frame used a fallback font.
  if (document.fonts.status === 'loading') document.fonts.ready.then(draw)
  function go(v: View, time?: number) {
    nativeGesture = undefined
    anchor = undefined
    leveling = false
    const far = Math.hypot(wrap(v.lon - view.lon) * Math.cos(v.lat * rad), v.lat - view.lat) / 180
    const deep = Math.abs(Math.log(v.zoom / view.zoom))
    drift.lat = drift.lon = 0
    flight = {
      from: { lat: view.lat, lon: view.lon, zoom: view.zoom, depth: view.depth },
      to: { ...v, depth: clamp(v.depth ?? midDepth, 0, 700) },
      start: performance.now(),
      time: calm.matches ? 0 : (time ?? Math.min(1700, 520 + 1100 * far + 260 * deep)),
    }
    wake()
  }
  function focusDepth(v: View) {
    // A 3D shortcut should still reveal depth after a view from overhead.
    if (manual && manual.tilt < 30) manual = undefined
    if (document.activeElement instanceof HTMLButtonElement) canvas.focus({ preventScroll: true })
    go(v)
  }
  function spin(on: boolean) {
    spinning = on && !detail && Boolean(gpu) && !calm.matches
    if (spinning) anchor = undefined
    $('spin').setAttribute('aria-pressed', String(spinning))
    wake()
  }
  $('spin').hidden = !gpu || calm.matches
  $('spin').onclick = () => {
    hovering = false
    spin(!spinning)
  }
  /** Taking hold of the globe ends flights and rotation. */
  function hold() {
    nativeGesture = undefined
    anchor = undefined
    leveling = false
    flight = undefined
    drift.lat = drift.lon = 0
    aim = view.zoom
    if (spinning) spin(false)
  }
  function refresh() {
    tooltip.hidden = true
    settled = false
    movedAt = performance.now()
    dirty = true
    wake()
  }
  function zoom(k: number, pointer?: MouseEvent) {
    flight = undefined
    leveling = false
    if (spinning) spin(false)
    drift.lat = drift.lon = 0
    const x = pointer?.offsetX ?? across,
      y = pointer?.offsetY ?? middle
    // Hold one point through a whole scroll. On the way into the 3D view the
    // globe tilts underneath the pointer, so hold on until it gets there.
    const now = performance.now()
    const same = anchor && !anchor.turning && Math.hypot(anchor.x - x, anchor.y - y) < 4 && (now - zoomedAt < 250 || detail < 1)
    if (!same) {
      if (pointer) anchorAt(x, y, true)
      else anchorCenter(true)
    }
    zoomedAt = now
    aim = clamp(aim * k, minZoom, maxZoom)
    wake()
  }
  const canOrbit = () => view.zoom >= closeZoom && !!layers.learned
  canvas.addEventListener('wheel', (e) => {
    e.preventDefault()
    if (nativeGesture || pair) return
    const k = scrollZoom(e, view.height)
    if (k !== 1) zoom(k, e)
  }, { passive: false })

  // WebKit can deliver part or all of a twist on the first and last
  // events. Touchscreen contacts already have their own pointer handlers.
  function trackpadGesture(e: Event) {
    e.preventDefault()
    if (pointers.size) return
    const { clientX, clientY, scale, rotation } = e as MouseEvent & { scale: number; rotation: number }
    if (e.type === 'gesturestart') {
      hold()
      nativeGesture = webkitGesture()
      const rect = canvas.getBoundingClientRect()
      if (Number.isFinite(clientX) && Number.isFinite(clientY)) anchorAt(clientX - rect.left, clientY - rect.top, true)
    }
    if (!nativeGesture) return
    const step = nativeGesture(scale, rotation)
    if (e.type === 'gestureend') nativeGesture = undefined
    if (step.turn && canOrbit()) changeAngles(step.turn, 0)
    else if (step.zoom === 1) return
    aim = view.zoom = clamp(view.zoom * step.zoom, minZoom, maxZoom)
    adjust()
  }
  for (const type of ['gesturestart', 'gesturechange', 'gestureend'])
    canvas.addEventListener(type, trackpadGesture, { passive: false })
  window.addEventListener('blur', () => {
    nativeGesture = undefined
  })
  document.addEventListener('keydown', (e) => {
    if (e.defaultPrevented) return
    const focused = e.target === canvas
    if (canOrbit() && e.key.startsWith('Arrow')) {
      if (e.altKey || e.ctrlKey || e.metaKey) return
      // Pinching or opening a deep link can leave focus on the page.
      // In that case the arrows act on the globe under the pointer.
      if (!focused && (e.target !== document.body || !canvas.matches(':hover') || !document.getSelection()?.isCollapsed)) return
      e.preventDefault()
      const x = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0,
        y = e.key === 'ArrowDown' ? 1 : e.key === 'ArrowUp' ? -1 : 0
      // Turn as a drag would, or look farther along in that direction.
      if (e.shiftKey) {
        hold()
        anchorAt(across, middle)
        move(-60 * x, -60 * y)
      } else orbit(-8 * x, -4 * y)
      return
    }
    if (!focused) return
    const step = 10 / view.zoom
    const to = { lat: flight?.to.lat ?? view.lat, lon: flight?.to.lon ?? view.lon, zoom: aim }
    switch (e.key) {
      case 'ArrowLeft':
      case 'ArrowRight':
      case 'ArrowUp':
      case 'ArrowDown': {
        const { east, north } = pan(
          e.key === 'ArrowLeft' ? step : e.key === 'ArrowRight' ? -step : 0,
          e.key === 'ArrowDown' ? -step : e.key === 'ArrowUp' ? step : 0,
          view,
        )
        to.lon = wrap(to.lon + east / Math.max(0.3, Math.cos(to.lat * rad)))
        to.lat = clamp(to.lat + north, -90, 90)
        break
      }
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
    if (spinning) spin(false)
    go(to, 240)
  })
  /** The recent earthquake under the pointer. Bigger ones win. */
  function recent(x: number, y: number) {
    if (layers.backtest) return
    let best: Live | undefined
    for (const e of pulses.live) {
      if (dot(e.point, axes[2]) < 0.02 || e.time > clock || (best && best.mag > e.mag)) continue
      // The tip of a beam counts as the earthquake too.
      const d = Math.min(...[0, view.tilt ? 0 : beam(e.mag)].map((h) => {
        const [u, w] = above(view, axes, e.point, h)
        return Math.hypot(u - x, w - y)
      }))
      if (d < Math.max(7, core(e.mag, dotScale()) + 3)) best = e
    }
    return best
  }
  /** The raised place under the pointer, unless an earthquake is closer. */
  function place(x: number, y: number) {
    if (replay || layers.backtest) return
    return pulses.raised.find((e) => inZone(view, axes, e.point, x, y))
  }
  function hit(x: number, y: number) {
    let min = 100,
      best: Quake | Feature | undefined
    for (const p of hits) {
      const d = (p.x - x) ** 2 + (p.y - y) ** 2
      if ('plane' in p.item && d < 60) return p.item
      if (d < min || (d === min && best && 'depth' in p.item && layers.backtest?.outcomes.get(p.item) === false)) {
        min = d
        best = p.item
      }
    }
    return best
  }
  let moved = 0
  function startPair() {
    if (orbiting) touchHint.hidden = true
    orbiting = false
    pairMoved = false
    pair = undefined
    if (pointers.size !== 2) return
    const [a, b] = [...pointers.values()]
    pair = twoFingers(a, b, view.zoom)
    const rect = canvas.getBoundingClientRect()
    anchorAt(pair.x - rect.left, pair.y - rect.top, true)
  }
  // The browser reports the two fingers separately. Read them together
  // once per frame, and include the final movement before either lifts.
  function updatePair() {
    if (!pairMoved || !pair) return
    pairMoved = false
    const [a, b] = [...pointers.values()]
    const close = canOrbit()
    const step = pair.move(a, b, close)
    aim = view.zoom = step.zoom
    if (step.turn) changeAngles(step.turn, 0)
    move(step.dx, step.dy)
    // Fingers may have twisted a little on the way in. Count from here when
    // a pinch reaches the 3D view, and let them continue without lifting.
    if (close !== canOrbit()) pair = twoFingers(a, b, view.zoom)
  }
  let flick = 0
  canvas.onpointerdown = (e) => {
    canvas.setPointerCapture(e.pointerId)
    pointers.set(e.pointerId, e)
    hold()
    startPair()
    dragging = true
    moved = pointers.size === 1 ? 0 : 10
    tooltip.hidden = true
  }
  canvas.onpointermove = (e) => {
    const old = pointers.get(e.pointerId)
    if (!old) {
      if (dragging || e.pointerType !== 'mouse') return
      hovering = true
      const fresh = recent(e.offsetX, e.offsetY)
      const spot = fresh ? undefined : place(e.offsetX, e.offsetY)
      const target = fresh ?? spot ?? hit(e.offsetX, e.offsetY)
      canvas.style.cursor = target ? 'pointer' : 'grab'
      tooltip.hidden = !target
      if (!target) return
      const [title, about] = fresh
        ? [`M${fresh.mag.toFixed(1)} · ${ago(clock - fresh.time)}`, fresh.place]
        : spot
          ? [spot.name, `${spot.chance} chance of ${spot.size}`]
        : 'plane' in target
          ? [`Group ${target.id}`, (target.surface.sheets.length === 2 ? '2 sheets' : '1 sheet') + (crossings(target).length ? ' · intersection' : '')]
          : 'depth' in target
            ? [`M${target.mag.toFixed(1)} · ${target.depth} km deep`, `${target.place} · ${target.time.slice(0, 10)}`]
            : ['', '']
      tooltip.classList.toggle('fresh', Boolean(fresh))
      tooltip.classList.toggle('spot', Boolean(spot))
      const head = document.createElement('b')
      const outcome = 'depth' in target ? layers.backtest?.outcomes.get(target) : undefined
      head.textContent = outcome === undefined ? title : (outcome ? 'Hit · ' : 'Miss · ') + title
      tooltip.replaceChildren(head, about)
      tooltip.style.left = Math.min(view.width - tooltip.offsetWidth - 12, e.offsetX + 14) + 'px'
      tooltip.style.top = Math.max(6, e.offsetY - tooltip.offsetHeight - 12) + 'px'
      return
    }
    pointers.set(e.pointerId, e)
    if (pointers.size > 1) {
      if (!pair) return
      pairMoved = true
      refresh()
      return
    }
    const dx = e.clientX - old.clientX,
      dy = e.clientY - old.clientY
    moved += Math.hypot(dx, dy)
    if (moved < 3) return
    canvas.style.cursor = 'grabbing'
    if (canOrbit()) {
      const other = e.shiftKey || e.ctrlKey || e.metaKey || (e.buttons & 2) > 0
      if ((mode === 'move') !== other) {
        // Shift can go down in the middle of a drag. Take hold again there.
        if (!anchor || anchor.turning) anchorAt(e.offsetX - dx, e.offsetY - dy)
        move(dx, dy)
      } else {
        orbiting = e.pointerType === 'touch'
        orbit(...dragTurn(dx, dy))
      }
      return
    }
    anchor = undefined
    const { east, north } = pan(dx, dy, view)
    const turn = east / (view.r * rad * Math.max(0.3, Math.cos(view.lat * rad))),
      tip = north / (view.r * rad)
    view.lon = wrap(view.lon + turn)
    view.lat = clamp(view.lat + tip, -90, 90)
    // Average the last few moves, so a flick keeps its speed.
    const dt = Math.max(4, e.timeStamp - flick)
    flick = e.timeStamp
    const mix = dt > 80 ? 1 : 0.35
    drift.lon += (turn / dt - drift.lon) * mix
    drift.lat += (tip / dt - drift.lat) * mix
    refresh()
  }
  function end(e: PointerEvent) {
    if (!pointers.has(e.pointerId)) return
    if (e.type === 'pointerup') updatePair()
    else anchor = undefined
    pointers.delete(e.pointerId)
    startPair()
    dragging = pointers.size > 0
    if (!dragging) canvas.style.cursor = 'grab'
    // Holding still before letting go means stay here.
    if (e.type !== 'pointerup' || calm.matches || dragging || e.timeStamp - flick > 60) drift.lat = drift.lon = 0
    if (dragging) flick = 0
    // Take the pivot's mark away.
    if (anchor?.turning) dirty = true
    wake()
    if (e.type !== 'pointerup' || moved >= 3 || e.button) return
    const fresh = recent(e.offsetX, e.offsetY)
    const spot = fresh ? undefined : place(e.offsetX, e.offsetY)
    if (fresh) ping(fresh)
    else if (spot) choose(spot)
    else select(hit(e.offsetX, e.offsetY))
  }
  canvas.onpointerup = canvas.onpointercancel = canvas.onlostpointercapture = end
  canvas.oncontextmenu = (e) => {
    if (canOrbit()) e.preventDefault()
  }
  /** Bring what was pressed to the middle, and look closer. */
  canvas.ondblclick = (e) => {
    const x = (e.offsetX - across) / view.r,
      y = (e.offsetY - middle) / view.r
    const spot = found(e.offsetX, e.offsetY)
    const point = spot?.point ?? underPointer(x, y, axes, view, detail * view.depth)
    if (!point) return
    const close = canOrbit()
    go({
      lat: Math.asin(point[2]) / rad,
      lon: Math.atan2(point[1], point[0]) / rad,
      depth: spot?.depth ?? (close ? view.depth : midDepth),
      zoom: Math.min(maxZoom, close ? view.zoom * 1.8 : layers.learned ? 6.5 : view.zoom * 2),
    })
  }
  canvas.onpointerleave = () => {
    tooltip.hidden = true
    hovering = false
    wake()
  }
  /** Draw the eye to a recent earthquake. Larger ones send waves around Earth. */
  function ping(e: Live) {
    pulses.ripple(e.point, liveColor, 58, `M${e.mag.toFixed(1)} · ${replay ? e.place : ago(clock - e.time)}`)
    if (e.mag >= 4.5 && !replay) pulses.wave(e.point)
    wake()
  }
  /** Play recent days back. Returns a way to stop early. */
  function play(from: number, to: number, time: number, step: (clock: number) => void, done: () => void) {
    replay = { from, to, start: performance.now(), time, step, done }
    wake()
    return () => {
      if (replay?.done === done) finish()
      wake()
    }
  }
  /** Arrive from farther out the first time the globe is seen. */
  function arrive() {
    if (!gpu || calm.matches) return
    Object.assign(view, { lon: wrap(initial.lon + 95), lat: 24, zoom: 0.62 })
    drawn = 0
    go(initial, 2300)
  }
  function changeAngles(yaw: number, pitch: number) {
    const angles = manual ?? view
    manual = { turn: wrap(angles.turn + yaw), tilt: clamp(angles.tilt + pitch, 0, +tilt.max) }
  }
  /** Turn, and aim at the depth of the anchor on the way. The camera's
   * angles are measured at its aim, so jumping there would jolt the view. */
  function turnBy(yaw: number, pitch: number) {
    if (anchor?.depth !== undefined) view.depth += (anchor.depth - view.depth) * (1 - Math.exp(-(Math.abs(yaw) + Math.abs(pitch)) / 20))
    changeAngles(yaw, pitch)
  }
  function orbit(yaw: number, pitch: number) {
    const held = anchor?.turning ? anchor : undefined
    hold()
    if (held) anchor = held
    else anchorCenter()
    if (anchor) anchor.turning = true
    turnBy(yaw, pitch)
    adjust()
  }
  /** Carry the anchor across the page. */
  function move(dx: number, dy: number) {
    if (!anchor) return
    const { depth, y } = carry(dy, view)
    anchor.x += dx
    anchor.y += y
    view.depth = depth
    adjust()
  }
  /** Go back to the angles that the 3D view opens with. */
  function level() {
    if (!manual) return
    hold()
    anchorCenter()
    if (anchor) anchor.turning = true
    leveling = true
    wake()
  }
  /** Redraw coarsely while a control moves, then once in full detail. */
  function adjust() {
    busyUntil = performance.now() + 120
    refresh()
  }
  tilt.oninput = () => orbit(0, +tilt.value - (manual ?? view).tilt)
  turn.oninput = () => orbit(wrap(+turn.value - (manual ?? view).turn), 0)
  for (const [id, does] of [['drag-turn', 'turn'], ['drag-move', 'move']] as const)
    $(id).onclick = () => {
      mode = does
      $('drag-turn').setAttribute('aria-pressed', String(mode === 'turn'))
      $('drag-move').setAttribute('aria-pressed', String(mode === 'move'))
    }
  return { view, go, focusDepth, zoom, level, draw, resize, ping, play, spin, arrive, adjust, gpu: Boolean(gpu), solid: Boolean(solid) }
}
