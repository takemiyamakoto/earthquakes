import { heatGrid, ramp } from './curvature-map.ts'
import type { Feature } from './catalog.ts'
import { outline } from './ellipsoid.ts'
import { camera, type Angles, type Axes } from './subsurface.ts'
import { clamp } from './catalog.ts'

// Build a north-west hillshade directly from NOAA's elevation samples. An
// orthographic software renderer keeps the atlas usable without a GPU.
export async function loadTerrain() {
  const image = new Image()
  image.src = './earth/elevation.png'
  await image.decode()
  const { width: w, height: h } = image
  const buffer = document.createElement('canvas')
  buffer.width = w
  buffer.height = h
  const ctx = buffer.getContext('2d')!
  ctx.drawImage(image, 0, 0)
  const pixels = ctx.getImageData(0, 0, w, h).data
  const map = new Uint8ClampedArray(w * h * 3)
  for (let i = 0; i < w * h; i++) {
    const z = pixels[4 * i] - 128
    const west = i % w === 0 ? i + w - 1 : i - 1
    const east = i % w === w - 1 ? i - w + 1 : i + 1
    const dx = pixels[4 * east] - pixels[4 * west]
    const dy = pixels[4 * Math.min(w * h - 1, i + w)] - pixels[4 * Math.max(0, i - w)]
    const shade = clamp((dx + dy) * 2.4, -34, 65)
    const detail = (((i * 16807) % 317) / 317 - 0.5) * 6
    const a = z >= 0 ? 1 : 0
    const coast =
      pixels[4 * west] >= 128 !== pixels[4 * east] >= 128 ||
      pixels[4 * (i - w)] >= 128 !== pixels[4 * (i + w)] >= 128
    const l =
      (a ? 28 + z * 0.34 + shade : Math.max(0, 17 + z * 0.24) + shade * 0.47) + detail + (coast ? 24 : 0)
    map[3 * i] = 4 + l * 0.91 + 4 * a
    map[3 * i + 1] = 15 + l * 1.17 + 7 * a
    map[3 * i + 2] = 28 + l * 1.48 + 8 * a
  }
  buffer.width = 1
  buffer.height = 1
  return { w, h, map }
}

/** `depth` is how far below the map center the view is aimed, in km. */
export type View = { lat: number; lon: number; zoom: number; depth?: number }
export type Scene = Required<View> & Angles & { axes?: Axes; x: number; y: number; r: number; width: number; height: number }
export class Earth {
  terrain?: Awaited<ReturnType<typeof loadTerrain>>
  buffer = document.createElement('canvas')
  key = ''
  active?: Feature[]
  heat?: ReturnType<typeof heatGrid>
  setCurvature(level?: Feature[]) {
    if (this.active === level) return
    this.active = level
    this.heat = level ? heatGrid(level) : undefined
    this.key = ''
  }

  draw(ctx: CanvasRenderingContext2D, v: Scene, moving: boolean, dpr: number) {
    const { x, y, r, width, height, lat, lon } = v
    const res = moving ? Math.min(0.82, 500 / Math.min(2 * r, height)) : Math.min(2, Math.max(1.25, dpr))
    const key = [x, y, r, width, height, lat, lon, v.turn, v.tilt, res, !!this.terrain].join(',')
    if (this.key === key) return
    this.key = key
    ctx.clearRect(0, 0, width, height)
    const halo = ctx.createRadialGradient(x, y, r - 1, x, y, r * 1.32)
    halo.addColorStop(0, '#5aacfaaa')
    halo.addColorStop(0.022, '#276eb765')
    halo.addColorStop(0.12, '#19568c49')
    halo.addColorStop(0.39, '#11395e30')
    halo.addColorStop(1, '#0a213700')
    ctx.fillStyle = halo
    ctx.fillRect(0, 0, width, height)
    const axes = v.axes ?? camera({ lat, lon, tilt: 0, turn: 0 })
    const { long, short, angle, polar } = outline(axes)
    const reach = r * long
    const left = Math.max(0, Math.floor(x - reach))
    const top = Math.max(0, Math.floor(y - reach))
    const w = Math.ceil((Math.min(width, x + reach) - left) * res)
    const h = Math.ceil((Math.min(height, y + reach) - top) * res)
    // Follow each ray to the ellipsoid, as leave in ellipsoid.ts does. There,
    // up leans toward the axis of rotation by `squash` times the height on it.
    const [px, py, pz] = axes.map((a) => a[2])
    const squash = (long / polar) ** 2 - 1
    const curve = 1 + squash * pz * pz
    this.buffer.width = w
    this.buffer.height = h
    const buf = this.buffer.getContext('2d')!
    const out = buf.createImageData(w, h)
    const heat = this.heat
    const pixels = out.data,
      data = this.terrain
    const tex = data?.map,
      tw = data?.w ?? 0,
      th = data?.h ?? 0
    for (let j = 0; j < h; j++) {
      const b = (y - top - (j + 0.5) / res) / r
      for (let i = 0; i < w; i++) {
        const a = (left + (i + 0.5) / res - x) / r
        const flat = a * px + b * py
        const half = squash * flat * pz
        const inside = half * half - curve * (a * a + b * b + squash * flat * flat - long * long)
        if (inside < 0) continue
        const near = (Math.sqrt(inside) - half) / curve
        const lean = squash * (flat + near * pz)
        const [ux, uy, uz] = [a + lean * px, b + lean * py, near + lean * pz]
        const size = Math.sqrt(ux * ux + uy * uy + uz * uz)
        const z = uz / size
        const component = (k: number) => (axes[0][k] * ux + axes[1][k] * uy + axes[2][k] * uz) / size
        const longitude = 0.5 + Math.atan2(component(1), component(0)) / (2 * Math.PI)
        const latitude = 0.5 - Math.asin(clamp(component(2), -1, 1)) / Math.PI
        const u = Math.floor(tw * longitude) % tw
        const t = Math.min(th - 1, Math.floor(th * latitude))
        const p = (j * w + i) * 4,
          q = 3 * (t * tw + u)
        const light = 0.64 + 0.41 * z + 0.29 * b - 0.16 * a
        const edge = 1 - z
        const rim = (edge ** 3 * 55 + edge ** 12 * 130) * (1 + b * 0.33)
        pixels[p] = (tex?.[q] ?? 8) * light + rim * 0.48
        pixels[p + 1] = (tex?.[q + 1] ?? 23) * light + rim * 0.82
        pixels[p + 2] = (tex?.[q + 2] ?? 38) * light + rim * 1.16
        if (heat) {
          // Interpolate the overlay's opacity separately from curvature.
          // A missing neighbor fades the footprint without inventing low curvature.
          const x = heat.width * longitude + heat.width - 0.5,
            y = clamp(heat.height * latitude - 0.5, 0, heat.height - 1)
          const col = Math.floor(x),
            row = Math.floor(y),
            dx = x - col,
            dy = y - row
          const left = col % heat.width,
            right = (col + 1) % heat.width
          const top = row * heat.width,
            bottom = Math.min(row + 1, heat.height - 1) * heat.width
          const a = heat.grid[top + left],
            b = heat.grid[top + right],
            c = heat.grid[bottom + left],
            d = heat.grid[bottom + right]
          if (a || b || c || d) {
            const opacity =
              ((a ? 1 - dx : 0) + (b ? dx : 0)) * (1 - dy) + ((c ? 1 - dx : 0) + (d ? dx : 0)) * dy
            if (opacity > 0) {
              const value = (a * (1 - dx) + b * dx) * (1 - dy) + (c * (1 - dx) + d * dx) * dy
              const rgb = ramp[Math.round(value / opacity)]
              for (let k = 0; k < 3; k++)
                pixels[p + k] = pixels[p + k] * (1 - 0.38 * opacity) + rgb[k] * 0.65 * opacity
            }
          }
        }
        pixels[p + 3] = 255
      }
    }
    buf.putImageData(out, 0, 0)
    ctx.save()
    ctx.beginPath()
    ctx.ellipse(x, y, r * short, r * long, -angle, 0, Math.PI * 2)
    ctx.clip()
    ctx.drawImage(this.buffer, left, top, w / res, h / res)
    ctx.restore()
    ctx.strokeStyle = '#a7d3f9b0'
    ctx.lineWidth = 1
    ctx.stroke()
  }
}
