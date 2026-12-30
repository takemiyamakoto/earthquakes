// Compare catalog epicenters with a fixed forecast mask. Filtering events
// changes the visible marks but never removes empty cells from the forecast.
import type { Quake, XYZ } from './catalog.ts'
import type { Cells } from './outlook.ts'
import type { Overlay, Pen } from './overlays.ts'

export const backtestColors = { hit: '#48edbd', miss: '#ff71bd', area: '#ff7448' }
export const trustColors = { history: '#bc9aff', mixed: '#6dd9ff', geometry: '#ffca60' }

export interface BacktestLayer {
  cells: Cells
  selected: Uint8Array
  outcomes: Map<Quake, boolean>
  overlay: Overlay
}

/** Cells.index tiles sin(latitude). Split the wide arcs near the poles
 * and keep both edges of the dateline on the same unit sphere. */
function polygons(cells: Cells, selected: Uint8Array, add: (cell: number, ring: XYZ[]) => void) {
  if (selected.length !== cells.n || selected.some((x) => x !== 0 && x !== 1))
    throw new RangeError('Expected a binary selection for every forecast cell')
  for (const { start, width } of cells.rings) {
    const south = (2 * start) / cells.n - 1
    const north = (2 * (start + width)) / cells.n - 1
    const steps = Math.ceil(72 / width)
    for (let i = 0; i < width; i++) {
      if (!selected[start + i]) continue
      const point = (j: number, z: number): XYZ => {
        const lon = (2 * Math.PI * (i + j / steps)) / width - Math.PI
        const c = Math.sqrt(1 - z * z)
        return [c * Math.cos(lon), c * Math.sin(lon), z]
      }
      const ring: XYZ[] = []
      for (let j = 0; j <= steps; j++) ring.push(point(j, south))
      for (let j = steps; j >= 0; j--) ring.push(point(j, north))
      add(start + i, ring)
    }
  }
}

/** Clip cells intersecting the horizon. */
function boundary(a: XYZ, b: XYZ, front: Pen['front']) {
  for (let i = 0; i < 12; i++) {
    const x = a[0] + b[0],
      y = a[1] + b[1],
      z = a[2] + b[2]
    const d = Math.hypot(x, y, z)
    const mid: XYZ = [x / d, y / d, z / d]
    if (front(mid)) a = mid
    else b = mid
  }
  return a
}

/** Build each supported polygon once. Cells of one color share a fill. */
function shade(
  cells: Cells,
  support: Uint8Array,
  colors: string[],
  opacity: number,
  band: (cell: number) => number,
): Overlay {
  const groups = colors.map(() => [] as XYZ[][])
  polygons(cells, support, (cell, ring) => groups[band(cell)].push(ring))
  return ({ ctx, X, Y, front }) => {
    ctx.save()
    ctx.globalAlpha = opacity
    for (let k = 0; k < groups.length; k++) {
      const shapes = groups[k]
      if (!shapes.length) continue
      ctx.beginPath()
      for (const ring of shapes) {
        const start = ring.findIndex(front)
        if (start < 0) continue
        let p = ring[start],
          inside = true
        ctx.moveTo(X(p), Y(p))
        for (let i = 1; i <= ring.length; i++) {
          const q = ring[(start + i) % ring.length]
          const next = front(q)
          if (next !== inside) {
            const edge = inside ? boundary(p, q, front) : boundary(q, p, front)
            ctx.lineTo(X(edge), Y(edge))
          }
          if (next && i < ring.length) ctx.lineTo(X(q), Y(q))
          p = q
          inside = next
        }
        ctx.closePath()
      }
      ctx.fillStyle = colors[k]
      ctx.fill()
    }
    ctx.restore()
  }
}

/** Weight of learned geometry in the blend, independent of event outcomes. */
export function trustOverlay(cells: Cells, weights: Float32Array, support: Uint8Array): Overlay {
  if (weights.length !== cells.n || weights.some((w) => !Number.isFinite(w) || w < 0 || w > 1))
    throw new RangeError('Expected a geometry weight from zero to one for every forecast cell')
  const colors = [trustColors.history, trustColors.mixed, trustColors.geometry]
  return shade(cells, support, colors, 0.78, (i) => (weights[i] < 1 / 3 ? 0 : weights[i] < 2 / 3 ? 1 : 2))
}

/** Highest coefficient in the three-map blend, independent of replay counts. */
export function mixtureOverlay(cells: Cells, weights: Float32Array, support: Uint8Array): Overlay {
  if (weights.length !== cells.n * 3 || support.length !== cells.n) throw new RangeError('Invalid mixture grid')
  return shade(cells, support, [trustColors.geometry, trustColors.history, trustColors.mixed], 0.8, (i) => {
    const k = i * 3
    const j = weights[k + 1] > weights[k] ? 1 : 0
    return weights[k + 2] > weights[k + j] ? 2 : j
  })
}

export function backtestLayer(cells: Cells, selected: Uint8Array, events: Quake[]): BacktestLayer {
  const overlay = shade(cells, selected, [backtestColors.area], 0.58, () => 0)
  const outcomes = new Map<Quake, boolean>()
  for (const event of events) outcomes.set(event, selected[cells.index(event.lat, event.lon)] === 1)
  return { cells, selected, outcomes, overlay }
}

export interface OutcomeMark {
  x: number
  y: number
  mag: number
  hit: boolean
}

/** A dark outline keeps the smaller marks visible over the shaded area.
 * Draw diamonds last so the circles cannot hide the misses. */
export function drawOutcomes(ctx: CanvasRenderingContext2D, marks: OutcomeMark[], scale: number) {
  ctx.save()
  ctx.lineJoin = 'round'
  ctx.strokeStyle = '#07121b'
  for (const hit of [true, false]) {
    ctx.beginPath()
    for (const mark of marks) {
      if (mark.hit !== hit) continue
      const { x, y, mag } = mark
      const r = (hit ? 2 : 3.15) * Math.min(1.7, scale) + 0.8 * Math.max(0, mag - 4.8)
      if (hit) {
        ctx.moveTo(x + r, y)
        ctx.arc(x, y, r, 0, 2 * Math.PI)
      } else {
        ctx.moveTo(x, y - r)
        ctx.lineTo(x + r, y)
        ctx.lineTo(x, y + r)
        ctx.lineTo(x - r, y)
      }
      ctx.closePath()
    }
    ctx.lineWidth = hit ? 1.4 : 2
    ctx.stroke()
    ctx.fillStyle = hit ? backtestColors.hit : backtestColors.miss
    ctx.fill()
  }
  ctx.restore()
}
