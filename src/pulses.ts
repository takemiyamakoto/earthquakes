// Animated marks above the globe: recent earthquakes, and a ripple wherever
// attention should go. Ripples are decoration, not a picture of seismic waves.
// The marks that do carry information of their own are in signals.ts.
import { dot, type XYZ } from './catalog.ts'
import type { Scene } from './earth.ts'
import { rho, screen } from './ellipsoid.ts'
import { alertColor, crossing, drawDial, drawRaised, drawWaves, lean, liveColor, nameWaves, travelling, type Box, type Frame, type Raised, type Sparks, type Wave } from './signals.ts'

/** A recent earthquake. It has no depth, by design. See feed.ts. */
export interface Live {
  id: string
  point: XYZ
  mag: number
  /** Milliseconds since 1970. */
  time: number
  place: string
}
interface Ripple {
  point: XYZ
  start: number
  color: string
  reach: number
  text?: string
}
export { liveColor }
const hour = 3_600_000
const tau = 2 * Math.PI
const length = 2600

/** Dot radius in pixels. It grows less with zoom than the catalog's dots. */
export const core = (mag: number, scale: number) => (2 + 1.15 * Math.max(0, mag - 2.5)) * Math.min(1.7, scale)
/** Beam height as a share of Earth's radius. Only sizes recorded worldwide get one. */
export const beam = (mag: number) => (mag < 4.5 ? 0 : 0.045 + 0.075 * (mag - 4.5))
/** A point straight above an epicenter, as a share of Earth's radius. */
export function above(v: Pick<Scene, 'x' | 'y' | 'r'>, axes: Frame['axes'], p: XYZ, height: number) {
  const { x, y } = screen(v, axes, p)
  return [x + dot(p, axes[0]) * v.r * height, y - dot(p, axes[1]) * v.r * height] as const
}
/** Spread the pulses out, so they do not beat together. */
const offset = (id: string) => {
  let n = 0
  for (const c of id) n = (n * 31 + c.charCodeAt(0)) % 997
  return n / 997
}
const settle = (t: number) => 1 - (1 - Math.min(1, Math.max(0, t))) ** 4

export class Pulses {
  live: Live[] = []
  raised: Raised[] = []
  /** The raised place that a reader picked, by cell. */
  picked = -1
  raisedColor = alertColor
  sparks?: Sparks
  /** Whether the week is being played back, so marks grow by its clock. */
  replaying = false
  /** Free pixels around the globe for the dial, and where panels begin. */
  room = 0
  left = 0
  right = Infinity
  reserved: Box[] = []
  private ripples: Ripple[] = []
  private waves: Wave[] = []
  private born = new Map<string, number>()

  ripple(point: XYZ, color: string, reach: number, text?: string) {
    this.ripples = [...this.ripples.slice(-7), { point, color, reach, text, start: performance.now() }]
  }
  /** Show surface waves crossing Earth, 88 minutes in seven seconds. */
  wave(point: XYZ) {
    this.waves = [...this.waves.slice(-2), { point, start: performance.now(), time: 7000 }]
  }
  /** Whether anything will look different in the next frame. */
  active(now: number, clock: number, calm: boolean) {
    this.ripples = this.ripples.filter((r) => now - r.start < length)
    this.waves = this.waves.filter((w) => now - w.start < w.time)
    if (this.ripples.length > 0) return true
    return !calm && (this.waves.length > 0 || this.raised.length > 0 || this.sparks !== undefined || this.live.some((e) => clock - e.time < 24 * hour))
  }
  /** New marks grow one after another, in the order in which they struck. */
  private growth(now: number, clock: number, calm: boolean) {
    if (calm) return () => 1
    if (this.replaying) return (e: Live) => settle((clock - e.time) / (3 * hour))
    const fresh = this.live.filter((e) => !this.born.has(e.id))
    // The feed lists the newest first.
    fresh.forEach((e, i) => this.born.set(e.id, now + (fresh.length > 3 ? (1900 * (fresh.length - i)) / fresh.length : 0)))
    return (e: Live) => settle((now - this.born.get(e.id)!) / 900)
  }

  draw(ctx: CanvasRenderingContext2D, v: Frame['v'], axes: [XYZ, XYZ, XYZ], scale: number, now: number, clock: number, calm: boolean) {
    ctx.clearRect(0, 0, v.width, v.height)
    const grown = this.growth(now, clock, calm)
    const frame: Frame = { ctx, v, axes, scale, now, clock, calm, grown, left: this.left + 8, right: Math.min(this.right, v.width) - 8, labels: [...this.reserved], marks: [] }
    // A replay hides what had not happened yet.
    const live = this.live.filter((e) => e.time <= clock)
    if (live.length && !v.tilt) drawDial(frame, live, this.room)
    this.sparks?.show(frame)
    const moving = this.replaying || v.tilt ? [] : travelling(live, clock)
    drawWaves(frame, moving, calm || v.tilt ? [] : this.waves)
    const place = (p: XYZ) => {
      const at = screen(v, axes, p)
      return at.z > 0.02 ? { ...at, angle: lean(axes, p) } : undefined
    }
    /** A circle lying on the ground flattens toward the edge. */
    const ring = (at: { x: number; y: number; z: number; angle: number }, radius: number) => {
      ctx.beginPath()
      ctx.ellipse(at.x, at.y, radius * at.z, radius, at.angle, 0, tau)
    }
    ctx.save()
    // Beams stand up from Earth. Past the edge, tall ones still show their tips.
    ctx.lineCap = 'round'
    for (const e of live) {
      const tall = v.tilt ? 0 : beam(e.mag) * grown(e)
      if (tall <= 0) continue
      const foot = screen(v, axes, e.point)
      const from = foot.z > 0 ? 0 : 1 / Math.max(1e-6, rho((foot.x - v.x) / v.r, (v.y - foot.y) / v.r, axes)) - 1
      if (from >= tall) continue
      const low = above(v, axes, e.point, from),
        high = above(v, axes, e.point, tall)
      const age = (clock - e.time) / hour
      const strength = age < 24 ? 1 : 0.62 - 0.4 * Math.min(1, age / 168)
      const fade = ctx.createLinearGradient(...low, ...high)
      fade.addColorStop(0, liveColor + '20')
      fade.addColorStop(1, liveColor)
      ctx.globalAlpha = strength
      ctx.strokeStyle = fade
      ctx.lineWidth = (e.mag >= 6 ? 2.6 : 1.7) * Math.min(1.6, scale)
      ctx.beginPath()
      ctx.moveTo(...low)
      ctx.lineTo(...high)
      ctx.stroke()
      ctx.fillStyle = age < 24 ? '#f6ffd0' : liveColor
      ctx.beginPath()
      ctx.arc(...high, (e.mag >= 6 ? 2.8 : 1.8) * Math.min(1.6, scale), 0, tau)
      ctx.fill()
    }
    ctx.strokeStyle = ctx.fillStyle = liveColor
    for (const e of live) {
      const at = place(e.point)
      if (!at) continue
      const age = (clock - e.time) / hour
      const k = grown(e)
      if (k <= 0) continue
      const r = core(e.mag, scale) * k
      if (age >= 24) {
        ctx.globalAlpha = 0.7 - 0.4 * Math.min(1, age / 168)
        ctx.lineWidth = 1.1
        ring(at, r + 0.8)
        ctx.stroke()
        continue
      }
      // The last hour beats fastest.
      if (!calm) {
        const period = age < 1 ? 1500 : 3400
        for (const lag of age < 1 ? [0, 0.5] : [0]) {
          const k = (now / period + offset(e.id) + lag) % 1
          ctx.globalAlpha = (1 - k) ** 1.6 * (age < 1 ? 0.95 : 0.7)
          ctx.lineWidth = 1.8
          ring(at, r + k * (9 + 3.4 * r))
          ctx.stroke()
        }
      }
      ctx.globalAlpha = 1
      ctx.lineWidth = 1.6
      ring(at, r + 0.6)
      ctx.fill()
      ctx.save()
      ctx.strokeStyle = '#0a1204'
      ctx.stroke()
      ctx.restore()
    }
    ctx.restore()
    drawRaised(frame, this.replaying ? [] : this.raised, this.picked, this.raisedColor)
    nameWaves(frame, moving)
    ctx.save()
    for (const { point, color, reach, text, start } of this.ripples) {
      if (v.tilt && !live.some(e => e.point === point)) continue
      const at = place(point)
      const t = (now - start) / length
      if (!at || t < 0 || t > 1) continue
      ctx.strokeStyle = color
      if (!calm)
        for (const lag of [0, 0.14, 0.28]) {
          const k = Math.min(1, Math.max(0, (t - lag) / 0.7))
          if (k <= 0 || k >= 1) continue
          ctx.globalAlpha = (1 - k) ** 1.4
          ctx.lineWidth = 2.6 * (1 - k) + 0.6
          ring(at, 5 + reach * scale * (1 - (1 - k) ** 3))
          ctx.stroke()
        }
      if (!text) continue
      ctx.globalAlpha = Math.min(1, t * 9, (1 - t) * 5)
      ctx.font = '600 12px Sora, system-ui, sans-serif'
      const w = ctx.measureText(text).width + 18
      const x = Math.min(v.width - w - 8, Math.max(8, at.x + 14)),
        y = Math.max(20, at.y - 26)
      ctx.beginPath()
      ctx.roundRect(x, y - 13, w, 25, 7)
      ctx.fillStyle = '#080d15e6'
      ctx.fill()
      ctx.lineWidth = 1
      ctx.stroke()
      ctx.fillStyle = '#ffffff'
      ctx.textBaseline = 'middle'
      ctx.fillText(text, x + 9, y)
    }
    ctx.restore()
  }
}
export { crossing }
