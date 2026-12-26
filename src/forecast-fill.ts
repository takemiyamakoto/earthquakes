// Display only. The probabilities for named places come from the original
// forecast, never from the colors or interpolated pixels on the globe.
import { busiest, circle, odds } from './ahead.ts'
import { R, rad, xyz, type XYZ } from './catalog.ts'
import type { Cells, Outlook } from './outlook.ts'
import type { Overlay } from './overlays.ts'

/** Apply the listed places' M5+ calculation at an arbitrary map center.
 * Include every cell in the circle, even those omitted from the shading. */
export function localOdds(f: Outlook, cells: Cells, lat: number, lon: number, bunch: number) {
  const spot = { cell: cells.index(lat, lon), lat, lon, expected: 0, usual: 0 }
  cells.near(lat, lon, circle, (i) => {
    spot.expected += f.rate[i]
    spot.usual += f.usual[i]
  })
  return odds(spot, 1, bunch).now
}

const colors = Array.from({ length: 32 }, (_, i) => {
  const t = i / 31
  return `rgba(${239 + 16 * t},${54 + 96 * t ** 2},${67 - 20 * t},${0.14 + 0.74 * t})`
})

/** Equal-area cells holding 90% of the expected count, grouped by log rate.
 * Saturating the busiest 21 keeps a single large sequence from washing out
 * all other regions. Recompute the scale for each new forecast. */
export function forecastBands(f: Outlook, cells: Cells) {
  const bands = colors.map(() => [] as XYZ[][])
  const list = busiest(f, 0.9)
  if (!list.length) return bands
  const low = Math.log(f.rate[list[list.length - 1]])
  const high = Math.log(f.rate[list.length > 21 ? list[20] : list[0]])
  // The grid tiles sin(latitude), so each cell has the same area even at
  // the poles. Subdivide very wide arcs there before projecting them.
  const edge = (i: number) => Math.asin((2 * i) / cells.n - 1) / rad
  for (const i of list) {
    const { start, width } = cells.rings.find((r) => i < r.start + r.width)!
    const a = edge(start),
      b = edge(start + width)
    const west = (360 * (i - start)) / width - 180
    const n = Math.ceil(72 / width)
    const ring: XYZ[] = []
    for (let j = 0; j <= n; j++) ring.push(xyz(a, west + (360 * j) / (width * n)))
    for (let j = n; j >= 0; j--) ring.push(xyz(b, west + (360 * j) / (width * n)))
    const t = high === low ? 1 : Math.min(1, (Math.log(f.rate[i]) - low) / (high - low))
    bands[Math.round(t * (colors.length - 1))].push(ring)
  }
  return bands
}

export function forecastFill(f: Outlook, cells: Cells): Overlay {
  const bands = forecastBands(f, cells)
  // Paint at about one pixel per cell, then let the canvas interpolate
  // between them. Keep a single buffer through rotation and zoom.
  const layer = document.createElement('canvas')
  const ink = layer.getContext('2d')!
  return ({ ctx, r, X, Y, front }) => {
    const { a, d } = ctx.getTransform()
    const width = ctx.canvas.width / a,
      height = ctx.canvas.height / d
    const scale = Math.min(1, (1.25 * R) / (r * cells.km))
    const w = Math.ceil(width * scale),
      h = Math.ceil(height * scale)
    if (layer.width < w) layer.width = Math.ceil(width)
    if (layer.height < h) layer.height = Math.ceil(height)
    ink.setTransform(w / width, 0, 0, h / height, 0, 0)
    ink.clearRect(0, 0, width + 1 / scale, height + 1 / scale)
    // Add fractional coverage along shared edges to avoid dark seams.
    ink.globalCompositeOperation = 'lighter'
    bands.forEach((shapes, i) => {
      ink.beginPath()
      for (const ring of shapes) {
        if (!ring.every(front)) continue
        ink.moveTo(X(ring[0]), Y(ring[0]))
        for (let k = 1; k < ring.length; k++) ink.lineTo(X(ring[k]), Y(ring[k]))
        ink.closePath()
      }
      ink.fillStyle = colors[i]
      ink.fill()
    })
    ctx.drawImage(layer, 0, 0, w, h, 0, 0, width, height)
  }
}
