// Animated marks above the globe: recent earthquakes, and a ripple wherever
// attention should go. Ripples are decoration, not a picture of seismic waves.
import { dot, type XYZ } from './catalog.ts'
import type { Scene } from './earth.ts'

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
export const liveColor = '#d6ff3d'
const hour = 3_600_000
const tau = 2 * Math.PI
const length = 2600

/** Dot radius in pixels. It grows less with zoom than the catalog's dots. */
export const core = (mag: number, scale: number) => (2 + 1.15 * Math.max(0, mag - 2.5)) * Math.min(1.7, scale)
/** Spread the pulses out, so they do not beat together. */
const offset = (id: string) => {
  let n = 0
  for (const c of id) n = (n * 31 + c.charCodeAt(0)) % 997
  return n / 997
}

export class Pulses {
  live: Live[] = []
  private ripples: Ripple[] = []

  ripple(point: XYZ, color: string, reach: number, text?: string) {
    this.ripples = [...this.ripples.slice(-7), { point, color, reach, text, start: performance.now() }]
  }
  /** Whether anything will look different in the next frame. */
  active(now: number, clock: number, calm: boolean) {
    this.ripples = this.ripples.filter((r) => now - r.start < length)
    return this.ripples.length > 0 || (!calm && this.live.some((e) => clock - e.time < 24 * hour))
  }

  draw(ctx: CanvasRenderingContext2D, v: Scene, axes: [XYZ, XYZ, XYZ], scale: number, now: number, clock: number, calm: boolean) {
    const [east, north, center] = axes
    ctx.clearRect(0, 0, v.width, v.height)
    const place = (p: XYZ) => {
      const z = dot(p, center)
      return z > 0.02 ? { x: v.x + dot(p, east) * v.r, y: v.y - dot(p, north) * v.r, z } : undefined
    }
    /** A circle lying on the sphere flattens toward the edge. */
    const ring = (at: { x: number; y: number; z: number }, radius: number) => {
      ctx.beginPath()
      ctx.ellipse(at.x, at.y, radius * at.z, radius, Math.atan2(at.y - v.y, at.x - v.x), 0, tau)
    }
    ctx.save()
    ctx.strokeStyle = ctx.fillStyle = liveColor
    for (const e of this.live) {
      const at = place(e.point)
      if (!at) continue
      const age = (clock - e.time) / hour
      const r = core(e.mag, scale)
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
    for (const { point, color, reach, text, start } of this.ripples) {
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
      ctx.font = '600 12px Geist'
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
