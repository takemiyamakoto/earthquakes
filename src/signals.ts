// Animated marks that carry information: places where the forecast is raised,
// surface waves on their way around Earth, random draws from the forecast, and
// a 24-hour dial around the globe. pulses.ts draws the earthquakes themselves.
import { dot, R, type XYZ } from './catalog.ts'
import type { Scene } from './earth.ts'
import { screen } from './ellipsoid.ts'
import { circle } from './ahead.ts'
import type { Cells } from './outlook.ts'
import type { Live } from './pulses.ts'

const tau = 2 * Math.PI
const minute = 60_000
export const liveColor = '#d6ff3d'
export const alertColor = '#ff5d57'

/** Everything a mark needs to find its place on the canvas. */
export interface Frame {
  ctx: CanvasRenderingContext2D
  v: Scene
  axes: [XYZ, XYZ, XYZ]
  scale: number
  /** Milliseconds for motion, and milliseconds since 1970 for ages. */
  now: number
  clock: number
  calm: boolean
  /** How far a new mark has grown, from 0 to 1. */
  grown: (e: Live) => number
  /** Horizontal space between the panels. */
  left: number
  right: number
  /** Labels placed so far in this frame, and marks they should leave clear. */
  labels: Box[]
  marks: Box[]
}
/** Left, top, width and height. */
export type Box = [number, number, number, number]
const meet = (a: Box, b: Box) => a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
/** The first free box. It may cover a mark, but never another label. */
export const free = (boxes: Box[], labels: Box[], marks: Box[]) =>
  boxes.find((b) => ![...labels, ...marks].some((o) => meet(b, o))) ?? boxes.find((b) => !labels.some((o) => meet(b, o)))
const spot = ({ v, axes }: Pick<Frame, 'v' | 'axes'>, p: XYZ) => screen(v, axes, p)

/** Points on the sphere at one angle from `p`. */
export function around(p: XYZ, angle: number, n = 72, from = 0, to = tau): XYZ[] {
  const [x, y, z] = p
  const flat = Math.hypot(x, y)
  const east: XYZ = flat < 1e-9 ? [1, 0, 0] : [-y / flat, x / flat, 0]
  const north: XYZ = [y * east[2] - z * east[1], z * east[0] - x * east[2], x * east[1] - y * east[0]]
  const [s, c] = [Math.sin(angle), Math.cos(angle)]
  return Array.from({ length: n + 1 }, (_, i) => {
    const t = from + ((to - from) * i) / n
    const [a, b] = [Math.cos(t) * s, Math.sin(t) * s]
    return [0, 1, 2].map((k) => p[k] * c + east[k] * a + north[k] * b) as XYZ
  })
}
/** Add the near side of a line on the sphere to the current path. */
function trace(f: Frame, points: XYZ[]) {
  let pen = false
  for (const p of points) {
    const { x, y, z } = spot(f, p)
    if (z <= 0) pen = false
    else if (pen) f.ctx.lineTo(x, y)
    else {
      f.ctx.moveTo(x, y)
      pen = true
    }
  }
}
/** A small label beside a point: on the right if there is room, else on the
 * left, else lower. Shorter words are tried next. Without room for those either,
 * the label is left out, unless it must show. */
export function tag(f: Frame, x: number, gap: number, y: number, drop: number, words: string[], color: string, must = false) {
  const { ctx } = f
  ctx.font = '600 11.5px Sora, system-ui, sans-serif'
  let last: Box | undefined
  for (const text of words) {
    const w = ctx.measureText(text).width + 14
    const boxes = [y, y + drop].flatMap((at) => {
      const top = Math.max(5.5, at - 10.5)
      const sides = [x + gap, x - gap - w].filter((left) => left >= f.left && left + w <= f.right)
      return (sides.length ? sides : [Math.max(f.left, Math.min(f.right - w, x - gap - w))]).map((left): Box => [left, top, w, 21])
    })
    last ??= boxes[0]
    const box = free(boxes, f.labels, f.marks)
    if (box) return paint(f, box, text, color, must)
  }
  if (must) paint(f, last!, words[0], color, must)
}
function paint(f: Frame, box: Box, text: string, color: string, solid: boolean) {
  const { ctx } = f
  const [left, top] = box
  f.labels.push(box)
  ctx.beginPath()
  ctx.roundRect(...box, 6)
  ctx.fillStyle = solid ? color : '#080d15e0'
  ctx.fill()
  ctx.lineWidth = 1
  ctx.strokeStyle = color
  ctx.stroke()
  ctx.fillStyle = solid ? '#12080a' : '#ffffff'
  ctx.textAlign = 'left'
  ctx.textBaseline = 'middle'
  ctx.fillText(text, left + 7, top + 11)
}

/** A listed circle of the forecast. */
export interface Raised {
  cell: number
  point: XYZ
  rank: number
  name: string
  /** Chance as text, such as "12%", and what it is a chance of. */
  chance: string
  size: string
  /** Expected events against the quiet level. */
  ratio: number
}
const zone = circle / R
/** Drawn at true size once it is large enough to see. */
export const zoneRadius = (r: number) => Math.max(13, r * Math.sin(zone))
/** A circle on the ground is foreshortened along the way that up leans. */
export const lean = (axes: Frame['axes'], p: XYZ) => Math.atan2(-dot(p, axes[1]), dot(p, axes[0]))
function zoneShape(v: Scene, axes: Frame['axes'], point: XYZ) {
  const { x, y, z } = spot({ v, axes }, point)
  if (z < 0.06) return
  return { x, y, z, angle: lean(axes, point), scale: Math.max(0.25, z) }
}

export function inZone(v: Scene, axes: [XYZ, XYZ, XYZ], point: XYZ, x: number, y: number): boolean {
  const shape = zoneShape(v, axes, point)
  if (!shape) return false
  // Undo the rotation and allow four screen pixels for taps on either axis.
  const dx = x - shape.x, dy = y - shape.y
  const c = Math.cos(shape.angle), s = Math.sin(shape.angle)
  const radius = zoneRadius(v.r)
  return Math.hypot((dx * c + dy * s) / (radius * shape.scale + 4), (dy * c - dx * s) / (radius + 4)) <= 1
}

export function drawRaised(f: Frame, list: Raised[], picked: number, color = alertColor) {
  const { ctx, v, now, calm } = f
  ctx.save()
  const size = zoneRadius(v.r)
  // The highest chance is drawn last, so it stays on top in a crowd.
  for (const e of [...list].reverse()) {
    const shape = zoneShape(v, f.axes, e.point)
    if (!shape) continue
    const { x, y, z, angle, scale } = shape
    const on = e.cell === picked
    f.marks.push([x - size * z * 0.8, y - size * 0.8, size * z * 1.6, size * 1.6])
    ctx.save()
    ctx.translate(x, y)
    // Lie flat on the sphere: circles narrow toward the edge.
    ctx.rotate(angle)
    ctx.scale(scale, 1)
    ctx.globalAlpha = Math.min(1, z * 3)
    const breath = calm ? 0.5 : 0.5 + 0.5 * Math.sin(now / 900 + e.rank * 1.7)
    const glow = ctx.createRadialGradient(0, 0, 0, 0, 0, size * 1.9)
    const heat = Math.min(1, 0.45 + 0.12 * e.ratio) * (0.62 + 0.38 * breath)
    glow.addColorStop(0, color + Math.round(190 * heat).toString(16).padStart(2, '0'))
    glow.addColorStop(0.5, color + Math.round(70 * heat).toString(16).padStart(2, '0'))
    glow.addColorStop(1, color + '00')
    ctx.fillStyle = glow
    ctx.beginPath()
    ctx.arc(0, 0, size * 1.9, 0, tau)
    ctx.fill()
    ctx.strokeStyle = color
    ctx.lineWidth = on ? 2.2 : 1.4
    ctx.beginPath()
    ctx.arc(0, 0, size, 0, tau)
    ctx.stroke()
    // Brackets turn slowly around the circle, faster while it is picked.
    const turn = calm ? 0 : ((now / (on ? 2600 : 7000)) * (e.rank % 2 ? 1 : -1)) % tau
    ctx.lineWidth = on ? 2.6 : 1.8
    for (let k = 0; k < 3; k++) {
      ctx.beginPath()
      ctx.arc(0, 0, size + 5 + (on ? 2 * breath : 0), turn + (k * tau) / 3, turn + (k * tau) / 3 + 0.95)
      ctx.stroke()
    }
    if (!calm) {
      const k = (now / 2800 + e.rank * 0.31) % 1
      ctx.globalAlpha *= (1 - k) ** 1.8 * 0.8
      ctx.lineWidth = 1.4
      ctx.beginPath()
      ctx.arc(0, 0, size + k * (size * 0.9 + 12), 0, tau)
      ctx.stroke()
    }
    ctx.restore()
  }
  // The picked place is named first, then the highest chance.
  ctx.globalAlpha = 1
  for (const e of [...list].sort((a, b) => Number(b.cell === picked) - Number(a.cell === picked) || a.rank - b.rank)) {
    const { x, y, z } = spot(f, e.point)
    // Under a panel, a label would lose its place.
    if (z < 0.2 || x < f.left || x > f.right || y < 0 || y > v.height) continue
    const on = e.cell === picked
    const short = [`${e.rank} · ${e.chance}`, `${e.rank}`]
    tag(f, x, size * z + 9, y - size * 0.55 - 5, size * 1.1 + 10, on || v.zoom > 2 ? [`${e.rank} · ${e.name} · ${e.chance}`, ...short] : short, color, on)
  }
  ctx.restore()
}

/** Long surface waves cross Earth at about 3.8 km/s, whatever the depth. */
export const waveSpeed = 3.8
/** Radians covered after `ms`, until the waves meet on the far side. */
export function covered(ms: number) {
  const angle = (waveSpeed * ms) / 1000 / R
  return angle > 0 && angle < Math.PI ? angle : undefined
}
export const crossing = (Math.PI * R * 1000) / waveSpeed
/** A wave shown faster than it happened, after a reader asks for one. */
export interface Wave {
  point: XYZ
  start: number
  /** Milliseconds for the whole trip. */
  time: number
}
function front(f: Frame, point: XYZ, angle: number, strength: number) {
  const { ctx } = f
  ctx.strokeStyle = liveColor
  // The first crest leads a short train.
  for (const [lag, share, width] of [[0, 1, 2], [0.022, 0.5, 1.5], [0.046, 0.26, 1.2], [0.074, 0.13, 1]]) {
    if (angle - lag <= 0) continue
    ctx.globalAlpha = strength * share
    ctx.lineWidth = width
    ctx.beginPath()
    trace(f, around(point, angle - lag, 150))
    ctx.stroke()
  }
}
/** Earthquakes whose surface waves are still on their way around Earth. */
export const travelling = (live: Live[], clock: number) => live.filter((e) => e.mag >= 4.5 && covered(clock - e.time) !== undefined)
export function drawWaves(f: Frame, live: Live[], waves: Wave[]) {
  const { ctx, now, clock } = f
  ctx.save()
  for (const e of live) {
    const angle = covered(clock - e.time)!
    front(f, e.point, angle, 0.95 - 0.5 * (angle / Math.PI))
  }
  for (const w of waves) {
    const t = (now - w.start) / w.time
    if (t <= 0 || t >= 1) continue
    front(f, w.point, t * Math.PI, Math.min(1, (1 - t) * 2.4) * 0.95)
  }
  ctx.restore()
}
/** Name each wave where its front lies closest to the middle of the view. Drawn
 * after the raised places, whose labels come first. */
export function nameWaves(f: Frame, live: Live[]) {
  f.ctx.save()
  for (const e of live) {
    const best = around(e.point, covered(f.clock - e.time)!, 48).reduce(
      (a, p) => {
        const at = spot(f, p)
        // Above the timeline, and clear of the panels.
        return at.z > a.z && at.x > f.left && at.x < f.right && at.y > 30 && at.y < 2 * f.v.y - 20 ? at : a
      },
      { x: 0, y: 0, z: 0.25 },
    )
    const waves = `Waves from M${e.mag.toFixed(1)}`
    if (best.z > 0.25) tag(f, best.x, 8, best.y - 14, 32, [`${waves}, ${Math.round((f.clock - e.time) / minute)} min on`, waves], liveColor)
  }
  f.ctx.restore()
}

/** Random draws from the forecast. Where they gather, chances are higher. They
 * flicker without rings or names, so they do not pass for earthquakes. */
export class Sparks {
  private sum: Float64Array
  private cells: Cells
  private lit: { point: XYZ; start: number; time: number; size: number }[] = []
  private last = 0
  constructor(rate: ArrayLike<number>, cells: Cells) {
    this.cells = cells
    this.sum = new Float64Array(rate.length)
    let total = 0
    for (let i = 0; i < rate.length; i++) this.sum[i] = total += rate[i]
  }
  /** The cell that holds the share `u` of all expected events. */
  draw(u: number) {
    const goal = u * this.sum[this.sum.length - 1]
    let low = 0,
      high = this.sum.length - 1
    while (low < high) {
      const mid = (low + high) >> 1
      if (this.sum[mid] > goal) high = mid
      else low = mid + 1
    }
    return low
  }
  show(f: Frame) {
    if (f.calm) return
    const { ctx, now } = f
    const gap = 1000 / 42
    if (now - this.last > 400) this.last = now - 400
    for (; this.last + gap < now; this.last += gap) {
      const i = this.draw(Math.random())
      const [lat, lon] = [this.cells.lat[i], this.cells.lon[i]].map((d) => (d * Math.PI) / 180)
      const c = Math.cos(lat)
      this.lit.push({ point: [c * Math.cos(lon), c * Math.sin(lon), Math.sin(lat)], start: this.last, time: 700 + 700 * Math.random(), size: 1 + 1.5 * Math.random() ** 3 })
    }
    this.lit = this.lit.filter((s) => now - s.start < s.time)
    ctx.save()
    ctx.globalCompositeOperation = 'lighter'
    for (const s of this.lit) {
      const { x, y, z } = spot(f, s.point)
      if (z < 0.05) continue
      const t = (now - s.start) / s.time
      const a = Math.min(1, t * 7) * (1 - t) ** 1.5 * Math.min(1, z * 3)
      const size = s.size * f.scale
      ctx.fillStyle = '#ffd9a0'
      ctx.globalAlpha = a * 0.22
      ctx.beginPath()
      ctx.arc(x, y, size * 4.2, 0, tau)
      ctx.fill()
      ctx.globalAlpha = a
      ctx.beginPath()
      ctx.arc(x, y, size, 0, tau)
      ctx.fill()
    }
    ctx.restore()
  }
}

/** Radians on the dial, with midnight UTC at the top. */
export const hand = (time: number) => ((time % 86_400_000) / 86_400_000) * tau - tau / 4
/** The past 24 hours as a dial around the globe. Marks grow outward with
 * magnitude and leave when the hand comes round to them again. */
export function drawDial(f: Frame, live: Live[], room: number) {
  const { ctx, v, clock, calm, now } = f
  const near = Math.min(1, Math.max(0, (1.32 - v.zoom) / 0.17))
  if (!near || room < 18) return
  const inner = v.r + Math.max(9, v.r * 0.036)
  const long = Math.min(30, room - (inner - v.r) - 2)
  const at = (angle: number, r: number) => [v.x + Math.cos(angle) * r, v.y + Math.sin(angle) * r] as const
  const line = (angle: number, a: number, b: number) => {
    ctx.moveTo(...at(angle, a))
    ctx.lineTo(...at(angle, b))
  }
  ctx.save()
  ctx.globalAlpha = near
  ctx.lineWidth = 1
  ctx.strokeStyle = '#b9d6ff26'
  ctx.beginPath()
  ctx.arc(v.x, v.y, inner, 0, tau)
  ctx.stroke()
  ctx.beginPath()
  for (let h = 0; h < 24; h++) line((h / 24) * tau, inner, inner + (h % 6 ? 3 : 7))
  ctx.strokeStyle = '#b9d6ff70'
  ctx.stroke()
  ctx.font = '10px Plex, monospace'
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  ctx.fillStyle = '#b9d6ff9c'
  const end = hand(clock)
  for (const h of [0, 6, 12, 18]) {
    const angle = (h / 24) * tau - tau / 4
    const [x, y] = at(angle, inner + 16)
    const near = (other: number) => Math.abs(Math.atan2(Math.sin(angle - other), Math.cos(angle - other)))
    // Give way to the hand and to marks long enough to reach the label.
    if (near(end) > 0.16 && !live.some((e) => clock - e.time < 86_400_000 && e.mag > 3.5 && near(hand(e.time)) < 0.045)) ctx.fillText(String(h).padStart(2, '0'), x, y)
  }
  // The hand leaves a fading trail, like a radar sweep.
  if (ctx.createConicGradient) {
    const sweep = ctx.createConicGradient(end, v.x, v.y)
    sweep.addColorStop(0, liveColor + '00')
    sweep.addColorStop(0.86, liveColor + '00')
    sweep.addColorStop(1, liveColor + '38')
    ctx.fillStyle = sweep
    ctx.beginPath()
    ctx.arc(v.x, v.y, inner + long, 0, tau)
    ctx.arc(v.x, v.y, inner, 0, tau, true)
    ctx.fill()
  }
  ctx.lineCap = 'round'
  for (const e of live) {
    const age = (clock - e.time) / 86_400_000
    if (age < 0 || age > 1) continue
    const angle = hand(e.time)
    const size = Math.min(1, Math.max(0.1, (e.mag - 2) / 5.5))
    // Pale, so the marks do not pass for the beams on the globe beside them.
    ctx.globalAlpha = near * (e.mag >= 4.5 ? 1 : 0.55) * (1 - 0.5 * age)
    ctx.strokeStyle = '#dcebff'
    ctx.lineWidth = e.mag >= 4.5 ? 2.2 : 1.2
    ctx.beginPath()
    line(angle, inner + 1.5, inner + 1.5 + size * long * f.grown(e))
    ctx.stroke()
  }
  ctx.globalAlpha = near
  ctx.strokeStyle = liveColor
  ctx.lineWidth = 1.6
  ctx.beginPath()
  line(end, inner - 5, inner + long)
  ctx.stroke()
  const beat = calm ? 0 : (now / 1600) % 1
  const [x, y] = at(end, inner - 5)
  ctx.fillStyle = liveColor
  ctx.beginPath()
  ctx.arc(x, y, 2.6, 0, tau)
  ctx.fill()
  ctx.globalAlpha = near * (1 - beat)
  ctx.beginPath()
  ctx.arc(x, y, 2.6 + 8 * beat, 0, tau)
  ctx.stroke()
  ctx.restore()
}
