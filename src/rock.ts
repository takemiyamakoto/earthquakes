// Draw the fitted 3D field between the terrain and earthquake layers. A small
// software depth buffer also works when the browser has no WebGL context.
import { clamp, dot, R, rad, xyz, type XYZ } from './catalog.ts'
import type { Scene } from './earth.ts'
import { onEarth, screen as seenAt } from './ellipsoid.ts'
import { coverage, radius, rim, type Axes, type Surface } from './subsurface.ts'
import type { SlabMesh } from './slabs.ts'
import type { Pen } from './overlays.ts'
import type { Box } from './signals.ts'

export type LocalSurface = Surface & { center: XYZ }

export function comparison({ ctx, X, Y, front }: Pen, mesh: SlabMesh) {
  ctx.save()
  ctx.beginPath()
  for (const [a, b] of mesh.contours) {
    if (!front(a) || !front(b)) continue
    ctx.moveTo(X(a), Y(a))
    ctx.lineTo(X(b), Y(b))
  }
  ctx.strokeStyle = '#c5aaff'
  ctx.lineWidth = 1.25
  ctx.stroke()
  ctx.restore()
}

/** Project a depth ruler parallel to the central vertical. Its length
 * changes with both magnification and foreshortening. */
export function scale(ctx: CanvasRenderingContext2D, v: Scene, axes: Axes, x: number): Box | undefined {
  const vertical = v.r * Math.sin(v.tilt * rad)
  const length = vertical * 700 / R
  if (length < 44) return
  const top = seenAt(v, axes, xyz(v.lat, v.lon)).y
  ctx.save()
  ctx.font = '11px Plex'
  ctx.textAlign = 'right'
  ctx.textBaseline = 'middle'
  ctx.fillStyle = '#e2f5ff'
  ctx.strokeStyle = '#04101dd9'
  ctx.lineWidth = 3
  ctx.lineJoin = 'round'
  ctx.beginPath()
  ctx.moveTo(x, top)
  ctx.lineTo(x, top + length)
  for (let depth = 0; depth <= 700; depth += 100) {
    const y = top + length * depth / 700
    const label = depth === 0 || depth === 700 || (length > 120 && depth % (length > 480 ? 100 : 200) === 0)
    ctx.moveTo(x - (label ? 7 : 3), y)
    ctx.lineTo(x, y)
    if (label) {
      const text = depth === 0 ? '0 km' : String(depth)
      ctx.strokeText(text, x - 11, y)
      ctx.fillText(text, x - 11, y)
    }
  }
  ctx.stroke()
  ctx.lineWidth = 1
  ctx.strokeStyle = '#b4ddf6bd'
  ctx.stroke()
  // The bar doubles as the key to the shape's colors, as in shells.ts.
  const tones = ctx.createLinearGradient(0, top, 0, top + length)
  tones.addColorStop(0, '#5cf7f2')
  tones.addColorStop(0.45, '#299eff')
  tones.addColorStop(1, '#545cff')
  ctx.fillStyle = tones
  ctx.fillRect(x - 1, top, 5, length)
  ctx.restore()
  return [x - 48, top - 10, 54, length + 20]
}
/** Direction of a site from Earth's center, to compare with positions there. */
const toward = (center: XYZ) => {
  const p = onEarth(center),
    length = Math.hypot(...p)
  return p.map((x) => x / length) as XYZ
}
const project = (points: Float32Array, i: number, a: XYZ) =>
  points[i] * a[0] + points[i + 1] * a[1] + points[i + 2] * a[2]

export function rocks() {
  const buffer = document.createElement('canvas')
  const ink = buffer.getContext('2d')!
  const sprite = document.createElement('canvas')
  sprite.width = sprite.height = 32
  const glow = sprite.getContext('2d')!
  const gradient = glow.createRadialGradient(16, 16, 0, 16, 16, 16)
  gradient.addColorStop(0, '#4ef0ff50')
  gradient.addColorStop(0.4, '#13c7ff26')
  gradient.addColorStop(1, '#1292ff00')
  glow.fillStyle = gradient
  glow.fillRect(0, 0, 32, 32)
  function distant(
    ctx: CanvasRenderingContext2D, v: Scene, axes: Axes, cloud: Float32Array,
    moving: boolean, opacity: number, mesh?: { center: XYZ },
  ) {
    const s = clamp(v.r / 100, 3.5, 16)
    const jump = moving ? 4 : 1
    ctx.save()
    ctx.globalCompositeOperation = 'lighter'
    const site = mesh && toward(mesh.center)
    // A shallow angle concentrates many distant samples into a few pixels.
    const alpha = (moving ? 0.54 : 0.18) * (1 - 0.8 * Math.sin(v.tilt * rad))
    for (let i = 0; i < cloud.length; i += 3 * jump) {
      const facing = project(cloud, i, axes[2])
      if (facing < 0) continue
      const x = v.x + v.r * project(cloud, i, axes[0]),
        y = v.y - v.r * project(cloud, i, axes[1])
      if (x < -s || y < -s || x > v.width + s || y > v.height + s) continue
      let strength = alpha * Math.min(1, facing * 4)
      if (site && opacity) {
        const length = Math.hypot(cloud[i], cloud[i + 1], cloud[i + 2])
        strength *= 1 - opacity * coverage(project(cloud, i, site) / length)
      }
      if (!strength) continue
      ctx.globalAlpha = strength
      ctx.drawImage(sprite, x - s, y - s, 2 * s, 2 * s)
    }
    ctx.restore()
  }
  // Project once per vertex. Interpolate light, depth and camera distance
  // over a triangle. Only the nearest enclosing surface contributes color.
  let screen = new Float32Array(0),
    zbuf = new Float32Array(0)
  let image: ImageData
  function local(ctx: CanvasRenderingContext2D, v: Scene, axes: Axes, mesh: LocalSurface, moving: boolean, opacity: number) {
    const { points, depth, normal, triangles } = mesh
    if (!triangles.length) return
    const ratio = moving ? 0.85 : Math.min(2, Math.max(1.25, devicePixelRatio))
    // Only the projected sampling area needs a depth buffer. Bound its
    // displacement from the central column by the surface arc length.
    const pad = 1.01 * v.r * radius / R
    const site = onEarth(mesh.center), center = toward(mesh.center)
    const cx = v.r * dot(site, axes[0]), cy = v.r * dot(site, axes[1])
    const x0 = Math.max(0, Math.floor(v.x + cx - pad - Math.max(0, cx) * 700 / R))
    const y0 = Math.max(0, Math.floor(v.y - cy - pad + Math.min(0, cy) * 700 / R))
    const w = Math.ceil(Math.min(v.width - x0, 2 * pad + Math.abs(cx) * 700 / R + 1) * ratio)
    const h = Math.ceil(Math.min(v.height - y0, 2 * pad + Math.abs(cy) * 700 / R + 1) * ratio)
    if (w <= 0 || h <= 0) return
    if (!image || w !== buffer.width || h !== buffer.height) {
      buffer.width = w
      buffer.height = h
      zbuf = new Float32Array(w * h)
      image = ink.createImageData(w, h)
    } else image.data.fill(0)
    zbuf.fill(-Infinity)
    const pixels = image.data
    if (screen.length < points.length * 2) screen = new Float32Array(points.length * 2)
    for (let i = 0; i < points.length; i += 3) {
      const k = i * 2
      const length = Math.hypot(points[i], points[i + 1], points[i + 2])
      screen[k] = ratio * (v.x - x0 + v.r * project(points, i, axes[0]))
      screen[k + 1] = ratio * (v.y - y0 - v.r * project(points, i, axes[1]))
      screen[k + 2] = project(points, i, axes[2])
      screen[k + 3] = depth[i / 3]
      screen[k + 4] = project(points, i, center) / length
      const nx = project(normal, i, axes[0]),
        ny = project(normal, i, axes[1]),
        nz = project(normal, i, axes[2])
      const light = Math.max(0, Math.sign(nz) * (-0.41 * nx + 0.74 * ny + 0.53 * nz))
      screen[k + 5] = 0.32 + 0.75 * light + 0.48 * (1 - Math.abs(nz)) ** 3
    }
    for (let i = 0; i < triangles.length; i += 3) {
      const a = triangles[i] * 6,
        b = triangles[i + 1] * 6,
        c = triangles[i + 2] * 6
      if (Math.max(screen[a + 4], screen[b + 4], screen[c + 4]) < rim) continue
      const ax = screen[a],
        ay = screen[a + 1],
        bx = screen[b],
        by = screen[b + 1],
        cx = screen[c],
        cy = screen[c + 1]
      const left = Math.max(0, Math.ceil(Math.min(ax, bx, cx))),
        right = Math.min(w - 1, Math.floor(Math.max(ax, bx, cx)))
      const top = Math.max(0, Math.ceil(Math.min(ay, by, cy))),
        end = Math.min(h - 1, Math.floor(Math.max(ay, by, cy)))
      const area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay)
      if (!area) continue
      for (let y = top; y <= end; y++)
        for (let x = left; x <= right; x++) {
          const u = ((x - ax) * (cy - ay) - (y - ay) * (cx - ax)) / area
          const t = ((bx - ax) * (y - ay) - (by - ay) * (x - ax)) / area
          const s = 1 - u - t
          if (Math.min(s, t, u) < -1e-6) continue
          const at = (offset: number) => screen[a + offset] * s + screen[b + offset] * u + screen[c + offset] * t
          const k = x + y * w,
            distance = at(2)
          if (distance <= 0 || distance <= zbuf[k]) continue
          const fade = coverage(at(4))
          if (!fade) continue
          zbuf[k] = distance
          const z = at(3),
            d = z / 700
          const br = at(5) + 0.18 * Math.max(0, 1 - Math.abs(z - 100 * Math.round(z / 100)) / 3)
          pixels[k * 4] = (36 + 64 * d) * br
          pixels[k * 4 + 1] = (235 - 112 * d) * br
          pixels[k * 4 + 2] = 255 * br
          pixels[k * 4 + 3] = 218 * fade * opacity
        }
    }
    ink.putImageData(image, 0, 0)
    ctx.drawImage(buffer, x0, y0, w / ratio, h / ratio)
  }
  return { distant, local }
}
