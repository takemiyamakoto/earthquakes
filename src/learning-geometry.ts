// Project Makoto's pre-2024 curved volume once. A new epicenter supplies
// no depth. Its possible depths come entirely from this historical fit.
import { clamp, dot, xyz, type XYZ } from './catalog.ts'
import type { Cells } from './outlook.ts'
import { ecef, geodetic } from './patches.ts'
import type { Component, Fit } from './subsurface.ts'

const step = 25 // km between depth samples
const bins = 700 / step
const radius = 3.5 // Gaussian standard deviations

// Match the quadratic patch's mean and covariance, as in Stable 3D.
// For independent centered u,v the quadratic terms shift the mean and
// add normal variance. Only the linear terms contribute to the slope.
function projection(p: Component, smoothing: number) {
  const [a, b] = p.spread
  const [u, v, normal] = p.axes
  const [bias, s, t, d, e, f] = p.coef
  const xx = d * a * a,
    xy = e * a * b,
    yy = f * b * b
  const residual = Math.sqrt(p.sigma ** 2 + 2 * xx ** 2 + xy ** 2 + 2 * yy ** 2)
  const mean = ecef(p.origin).map((x, j) => x + (bias + xx + yy) * normal[j]) as XYZ
  const [lat, lon, depth] = geodetic(mean)
  // Factors of the 3D covariance in the local east, north, down frame.
  const factor = (axis: XYZ): XYZ => {
    const w = dot(axis, normal)
    return [a * (dot(axis, u) + s * w), b * (dot(axis, v) + t * w), residual * w]
  }
  const east = factor(xyz(0, lon + 90)),
    north = factor(xyz(lat + 90, lon))
  const down = factor(xyz(-lat, lon + 180))
  const x = dot(east, east) + smoothing ** 2,
    y = dot(north, north) + smoothing ** 2
  const cross = dot(east, north)
  const det = x * y - cross * cross
  const i = y / det,
    j = -cross / det,
    k = x / det
  const dx = dot(down, east),
    dy = dot(down, north)
  const sx = i * dx + j * dy,
    sy = j * dx + k * dy
  const variance = Math.max(0, dot(down, down) - sx * dx - sy * dy)
  // Smooth depth by one bin to avoid sharp changes at bin edges.
  const sigma = Math.sqrt(variance + step ** 2)
  const reach = radius * Math.sqrt((x + y + Math.hypot(x - y, 2 * cross)) / 2)
  return { lat, lon, depth, i, j, k, sx, sy, sigma, reach }
}

function profiles(cells: Cells, fit: Fit, smoothing: number) {
  const roots = new Float64Array(cells.n * bins)
  const mass = new Float64Array(cells.n)
  const column = new Float64Array(bins)
  for (const p of fit.patches) {
    const { lat, lon, depth, i, j, k, sx, sy, sigma, reach } = projection(p, smoothing)
    const samples: { cell: number; weight: number; mean: number }[] = []
    let sum = 0
    cells.near(lat, lon, reach, (cell, x, y) => {
      const q = i * x * x + 2 * j * x * y + k * y * y
      if (q > radius ** 2) return
      const weight = Math.exp(-0.5 * q)
      sum += weight
      samples.push({ cell, weight, mean: clamp(depth + sx * x + sy * y, 0, 700) })
    })
    // Preserve component mass and allow multiple separate depth modes.
    for (const { cell, weight, mean } of samples) {
      const lo = Math.max(0, Math.ceil((mean - 4 * sigma) / step - 0.5))
      const hi = Math.min(bins - 1, Math.floor((mean + 4 * sigma) / step - 0.5))
      let total = 0
      for (let b = lo; b <= hi; b++) {
        const z = (step * (b + 0.5) - mean) / sigma
        column[b] = Math.exp(-0.5 * z * z)
        total += column[b]
      }
      const m = (p.weight * weight) / sum
      mass[cell] += m
      for (let b = lo; b <= hi; b++) roots[cell * bins + b] += (m * column[b]) / total
    }
  }
  for (let i = 0; i < cells.n; i++) {
    if (!mass[i]) continue
    for (let j = i * bins; j < (i + 1) * bins; j++) roots[j] = Math.sqrt(roots[j] / mass[i])
  }
  return { roots, mass }
}

/** Matched, unit-mass distributions for a single observation. */
export function spatialKernel(cells: Cells, fit: Fit) {
  if (!Number.isInteger(fit.fit.years[1]) || fit.fit.years[1] > 2023)
    throw new RangeError('Expected a historical fit through 2023 or earlier')
  const smoothing = Math.max(36, 0.42 * cells.km)
  const { roots, mass } = profiles(cells, fit, smoothing)
  const prior = 1 / cells.n
  const source = new Float64Array(bins)
  return (lat: number, lon: number, mag: number) => {
    if (!Number.isFinite(lat) || Math.abs(lat) > 90 || !Number.isFinite(lon) || !Number.isFinite(mag))
      throw new RangeError('Invalid epicenter or magnitude')
    const width = 36 * (105 / 36) ** clamp((mag - 4.8) / (8.5 - 4.8), 0, 1)
    const points: { cell: number; radial: number; geometry: number }[] = []
    source.fill(0)
    let total = 0,
      local = 0,
      area = 0
    cells.near(lat, lon, radius * Math.max(width, smoothing), (cell, _east, _north, km) => {
      if (km <= radius * width) {
        const radial = Math.exp(-0.5 * (km / width) ** 2)
        points.push({ cell, radial, geometry: radial })
        total += radial
      }
      if (km > radius * smoothing) return
      const w = Math.exp(-0.5 * (km / smoothing) ** 2)
      area += w
      const m = w * mass[cell]
      if (!m) return
      local += m
      for (let b = 0; b < bins; b++) source[b] += m * roots[cell * bins + b] ** 2
    })
    if (!points.length) return [{ cell: cells.index(lat, lon), radial: 1, geometry: 1 }]
    let adjusted = total
    if (local > 0) {
      adjusted = 0
      for (let b = 0; b < bins; b++) source[b] = Math.sqrt(source[b] / local)
      const trust = (0.6 * local) / (local + area * prior)
      for (const p of points) {
        const m = mass[p.cell]
        // Bhattacharyya affinity is 1 for identical depth distributions.
        // Bound the tilt and shrink it at either end with sparse support.
        let affinity = 0
        for (let b = 0; b < bins; b++) affinity += source[b] * roots[p.cell * bins + b]
        p.geometry *= 1 + trust * (m / (m + prior)) * (2 * affinity - 1)
        adjusted += p.geometry
      }
    }
    for (const p of points) {
      p.radial /= total
      p.geometry /= adjusted
    }
    return points
  }
}
