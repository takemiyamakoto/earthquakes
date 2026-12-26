// Draw the fitted 3D field between the terrain and earthquake layers. A small
// software depth buffer also works when the browser has no WebGL context.
import { clamp, R, rad, xyz, type XYZ } from './catalog.ts'
import type { Scene } from './earth.ts'
import { rim, width, type Axes, type Cut, type Surface } from './subsurface.ts'
import type { SlabMesh } from './slabs.ts'
import type { Pen } from './overlays.ts'

export function comparison({ ctx, X, Y }: Pen, mesh: SlabMesh, center: XYZ, cut: boolean) {
  ctx.save()
  ctx.beginPath()
  for (const [a, b] of mesh.contours) {
    const limit = cut ? rim * Math.hypot(...a) : 0
    if (a[0] * center[0] + a[1] * center[1] + a[2] * center[2] < limit) continue
    ctx.moveTo(X(a), Y(a))
    ctx.lineTo(X(b), Y(b))
  }
  ctx.strokeStyle = '#c5aaff'
  ctx.lineWidth = cut ? 1.5 : 1
  ctx.stroke()
  ctx.restore()
}

export function scale(pen: Pen, v: Scene, cut: Cut) {
  const { ctx } = pen
  ctx.save()
  const tilt = cut.tilt * rad
  const x = v.x,
    y = v.y,
    a = width * v.r,
    b = a * Math.cos(tilt),
    c = rim * v.r * Math.sin(tilt)
  const bottom = 1 - 700 / R
  const ring = (z: number) => {
    const k = 1 - z / R
    ctx.beginPath()
    ctx.ellipse(x, y - c * k, a * k, b * k, 0, 0, Math.PI * 2)
    ctx.stroke()
  }
  ctx.strokeStyle = '#9bd7f357'
  ctx.lineWidth = 1
  ring(700)
  ctx.fillStyle = '#1e527731'
  ctx.fill()
  for (let i = 0; i < 16; i++) {
    const dx = a * Math.cos((i * Math.PI) / 8),
      dy = b * Math.sin((i * Math.PI) / 8) - c
    ctx.beginPath()
    ctx.moveTo(x + dx, y + dy)
    ctx.lineTo(x + dx * bottom, y + dy * bottom)
    ctx.strokeStyle = i % 4 ? '#9bd7f32b' : '#9bd7f37a'
    ctx.stroke()
  }
  ctx.strokeStyle = '#b6e6ffac'
  ring(0)
  ctx.font = '11px Plex'
  ctx.textAlign = 'right'
  ctx.textBaseline = 'middle'
  ctx.fillStyle = '#c1dbea'
  for (const depth of [0, 100, 300, 500, 700]) {
    const k = 1 - depth / R
    if (depth && depth < 700) {
      ctx.setLineDash([3, 5])
      ctx.strokeStyle = '#9bd7f33d'
      ring(depth)
      ctx.setLineDash([])
    }
    if ((depth === 100 && (c * 100) / R < 17) || (depth && depth < 700 && (c * 200) / R < 17)) continue
    const left = x - a * k,
      top = y - c * k
    ctx.strokeStyle = '#b4ddf6'
    ctx.beginPath()
    ctx.moveTo(left - 6, top)
    ctx.lineTo(left + 2, top)
    ctx.stroke()
    ctx.fillText(depth === 0 && left > 45 ? '0 km' : String(depth), left - 9, top)
  }
  ctx.restore()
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
  function distant(ctx: CanvasRenderingContext2D, v: Scene, axes: Axes, cloud: Float32Array, moving: boolean) {
    const s = clamp(v.r / 100, 3.5, 16)
    const jump = moving ? 4 : 1
    ctx.save()
    ctx.globalCompositeOperation = 'lighter'
    ctx.globalAlpha = moving ? 0.54 : 0.18
    for (let i = 0; i < cloud.length; i += 3 * jump) {
      if (project(cloud, i, axes[2]) < 0) continue
      const x = v.x + v.r * project(cloud, i, axes[0]),
        y = v.y - v.r * project(cloud, i, axes[1])
      if (x > -s && y > -s && x < v.width + s && y < v.height + s) ctx.drawImage(sprite, x - s, y - s, 2 * s, 2 * s)
    }
    ctx.restore()
  }
  // Project once per vertex. Interpolate light, depth and camera distance
  // over a triangle. Only the nearest enclosing surface contributes color.
  let screen = new Float32Array(0),
    zbuf = new Float32Array(0)
  function local(ctx: CanvasRenderingContext2D, v: Scene, axes: Axes, cut: Cut, mesh: Surface, moving: boolean) {
    const { points, normal, triangles } = mesh
    if (!triangles.length) return
    const ratio = moving ? 0.85 : Math.min(2, Math.max(1.25, devicePixelRatio))
    const w = Math.ceil(v.width * ratio),
      h = Math.ceil(v.height * ratio)
    if (w !== buffer.width || h !== buffer.height) {
      buffer.width = w
      buffer.height = h
      zbuf = new Float32Array(w * h)
    }
    zbuf.fill(-Infinity)
    const image = ink.createImageData(w, h)
    const pixels = image.data
    if (screen.length < points.length * 2) screen = new Float32Array(points.length * 2)
    const center = xyz(cut.lat, cut.lon)
    for (let i = 0; i < points.length; i += 3) {
      const k = i * 2
      const length = Math.hypot(points[i], points[i + 1], points[i + 2])
      screen[k] = ratio * (v.x + v.r * project(points, i, axes[0]))
      screen[k + 1] = ratio * (v.y - v.r * project(points, i, axes[1]))
      screen[k + 2] = project(points, i, axes[2])
      screen[k + 3] = (1 - length) * R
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
          if (distance <= zbuf[k] || at(4) < rim) continue
          zbuf[k] = distance
          const z = at(3),
            d = z / 700
          const br = at(5) + 0.18 * Math.max(0, 1 - Math.abs(z - 100 * Math.round(z / 100)) / 3)
          pixels[k * 4] = (36 + 64 * d) * br
          pixels[k * 4 + 1] = (235 - 112 * d) * br
          pixels[k * 4 + 2] = 255 * br
          pixels[k * 4 + 3] = 218
        }
    }
    ink.putImageData(image, 0, 0)
    ctx.drawImage(buffer, 0, 0, v.width, v.height)
  }
  return { distant, local }
}
