import { frame, rad, R, xyz, type Feature } from './catalog.ts'
import { curvature, curvatureColors, supported } from './manifolds.ts'

// Build one global 0.2° display raster at a time. The occurrence test samples
// the analytic sheets at cell centers directly and never reads this image.
const width = 1800,
  height = 900
const palette = curvatureColors.map((color) => [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16)))
export const ramp = Array.from({ length: 256 }, (_, i) => {
  const at = (i / 255) * (palette.length - 1),
    j = Math.min(palette.length - 2, Math.floor(at))
  return palette[j].map((v, k) => v + (palette[j + 1][k] - v) * (at - j))
})

export function heatGrid(level: Feature[]) {
  const grid = new Uint8Array(width * height)
  for (const f of level) {
    const [lat, lon] = f.center
    const { project } = frame(f)
    for (const sheet of f.surface.sheets) {
      const radius = (Math.hypot(...sheet.center) + 2 * sheet.spread[0]) / R / rad
      const extent =
        Math.abs(lat) + radius >= 90
          ? 180
          : Math.asin(Math.sin(radius * rad) / Math.cos(lat * rad)) / rad
      const min = Math.max(0, Math.floor((90 - lat - radius) * 5))
      const max = Math.min(height, Math.ceil((90 - lat + radius) * 5))
      for (let j = min; j < max; j++) {
        const phi = 90 - (j + 0.5) / 5
        for (let i = Math.floor((lon - extent + 180) * 5); i < (lon + extent + 180) * 5; i++) {
          const p = j * width + ((i + width) % width)
          const [x, y] = project(xyz(phi, (i + 0.5) / 5 - 180))
          if (supported(sheet, x, y)) {
            const value = 1 + Math.round(254 * Math.min(1, (curvature(sheet.coef, x, y) * 1000) / 3))
            if (value > grid[p]) grid[p] = value
          }
        }
      }
    }
  }
  return { grid, width, height }
}
