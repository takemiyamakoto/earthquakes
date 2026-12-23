// Chances of later earthquakes from those already recorded. This mirrors
// research/outlook, cell by cell, and knows nothing about the page. Only
// events before the issue time are read, and depth is never needed.
import { rad, R } from './catalog.ts'

/** Days since 1970, latitude, longitude and magnitude. */
export interface Shock {
  time: number
  lat: number
  lon: number
  mag: number
}
interface Crease {
  axes: [number, number][]
  bias: number
  weight: number
}
export interface Surface {
  columns: number[]
  mean: number[]
  deviation: number[]
  bias: number
  tilt: number[]
  creases: Crease[]
}
export interface OutlookModel {
  bands: number
  minimum_magnitude: number
  memory_days: number
  trained_through: string
  features: string[]
  /** Features read from the maps, in map order. */
  fixed: number[]
  /** Lowest and highest value of each stored map. */
  ranges: [number, number][]
  horizons: { days: number; parameters: number[]; surface: Surface | null }[]
  /** Share of M5+ earthquakes at or above each magnitude. */
  sizes: { magnitude: number; share: number }[]
}

/** Equal-area cells. The same construction as research/atlas/src/grid.rs. */
export class Cells {
  lat: Float64Array
  lon: Float64Array
  rings: { lat: number; start: number; width: number }[] = []
  n: number
  km: number
  constructor(bands: number) {
    const widths = Array.from({ length: bands }, (_, i) =>
      Math.round(2 * bands * Math.sin((Math.PI * (i + 0.5)) / bands)),
    )
    this.n = widths.reduce((a, b) => a + b)
    this.km = Math.sqrt((4 * Math.PI * R * R) / this.n)
    this.lat = new Float64Array(this.n)
    this.lon = new Float64Array(this.n)
    let start = 0
    for (const width of widths) {
      const lat = Math.asin((2 * start + width) / this.n - 1) / rad
      this.rings.push({ lat, start, width })
      for (let j = 0; j < width; j++) {
        this.lat[start + j] = lat
        this.lon[start + j] = (360 * (j + 0.5)) / width - 180
      }
      start += width
    }
  }
  index(lat: number, lon: number) {
    const y = Math.min(this.n - 1, Math.floor((this.n * (1 + Math.sin(lat * rad))) / 2))
    let low = 0,
      high = this.rings.length
    while (high - low > 1) {
      const mid = (low + high) >> 1
      if (this.rings[mid].start <= y) low = mid
      else high = mid
    }
    const { start, width } = this.rings[low]
    const turn = (((lon + 180) % 360) + 360) % 360
    return start + Math.min(width - 1, Math.floor((turn * width) / 360))
  }
  /** Visit cells whose centers lie within `km`, with offsets east and north. */
  near(lat: number, lon: number, km: number, visit: (cell: number, east: number, north: number, r: number) => void) {
    const angle = Math.min(km / R, Math.PI)
    const [s0, c0] = [Math.sin(lat * rad), Math.cos(lat * rad)]
    for (const ring of this.rings) {
      if (Math.abs(ring.lat - lat) * rad > angle) continue
      const [s, c] = [Math.sin(ring.lat * rad), Math.cos(ring.lat * rad)]
      const reach = (Math.cos(angle) - s * s0) / Math.max(1e-12, c * c0)
      const half = reach <= -1 ? 180 : Math.acos(Math.min(1, reach)) / rad
      const step = 360 / ring.width
      const span = Math.floor(half / step) + 2
      const mid = Math.floor(((((lon + 180) % 360) + 360) % 360) / step)
      const all = 2 * span + 1 >= ring.width
      for (let k = all ? 0 : mid - span; k <= (all ? ring.width - 1 : mid + span); k++) {
        const j = ((k % ring.width) + ring.width) % ring.width
        const turn = (this.lon[ring.start + j] - lon) * rad
        const x = c * Math.sin(turn),
          y = s * c0 - c * s0 * Math.cos(turn)
        const z = s * s0 + c * c0 * Math.cos(turn)
        const flat = Math.hypot(x, y)
        const a = Math.atan2(flat, z)
        if (a > angle) continue
        const scale = flat < 1e-12 ? 0 : (R * a) / flat
        visit(ring.start + j, x * scale, y * scale, R * a)
      }
    }
  }
}

export function etas(x: number[], minimum: number) {
  const [mu, k, c, p1, d2, q1] = [Math.exp(x[0]), Math.exp(x[1]), Math.exp(x[3]), Math.exp(x[4]), Math.exp(2 * x[5]), Math.exp(x[7])]
  return {
    mu,
    omori: (s: number) => (s <= 0 ? 0 : -Math.expm1(-p1 * Math.log1p(s / c))),
    own: (m: number) => k * Math.exp(x[2] * (m - minimum)),
    size: (m: number) => d2 * Math.exp(x[6] * (m - minimum)),
    spread: (r2: number, size: number) => (q1 / (Math.PI * size)) * (1 + r2 / size) ** (-q1 - 1),
    inside: (m: number, size: number) => 1 - (1 + cutoff(m) ** 2 / size) ** -q1,
  }
}
export const cutoff = (m: number) => 100 + 4 * 10 ** (0.5 * m - 1.8)

/** Log ratio of the surface to the reference at one point. */
export function lift(s: Surface, x: ArrayLike<number>) {
  const z = s.columns.map((c, k) => Math.max(-4, Math.min(4, (x[c] - s.mean[k]) / s.deviation[k])))
  let g = s.bias
  for (let k = 0; k < z.length; k++) g += s.tilt[k] * z[k]
  for (const { axes, bias, weight } of s.creases) {
    let v = bias
    for (const [i, a] of axes) v += a * z[i]
    if (v > 0) g += weight * v
  }
  return Math.max(-3, Math.min(3, g))
}

/** Map values stored as bytes between known limits. */
export function unpack(model: OutlookModel, bytes: Uint8Array) {
  const { n } = new Cells(model.bands)
  if (bytes.length !== n * model.ranges.length) throw new Error('The forecast maps do not match the model')
  return model.ranges.map(([low, high], k) =>
    Float32Array.from(bytes.subarray(k * n, (k + 1) * n), (b) => low + ((high - low) * b) / 255),
  )
}

export interface Outlook {
  issue: number
  days: number
  /** Expected M5+ earthquakes per cell over the whole horizon. */
  rate: Float64Array
  /** The same without any recent activity: the long-run pace. */
  usual: Float64Array
}

/** Cells one earthquake reaches: its share of offspring, and the distance. */
interface Footprint {
  cell: Int32Array
  part: Float32Array
  r: Float32Array
}

export class Forecaster {
  cells: Cells
  // Footprints never change, so later issues reuse them.
  private prints = new Map<number, WeakMap<Shock, Footprint>>()
  share: Float64Array
  model: OutlookModel
  maps: Float32Array[]
  constructor(model: OutlookModel, bytes: Uint8Array) {
    this.model = model
    this.cells = new Cells(model.bands)
    this.maps = unpack(model, bytes)
    // The first map is ln(share x cells). Rounding it breaks the exact sum.
    this.share = Float64Array.from(this.maps[0], (v) => Math.exp(v) / this.cells.n)
    const total = this.share.reduce((a, b) => a + b, 0)
    this.share.forEach((v, i) => (this.share[i] = v / total))
  }

  private footprint(e: Shock, days: number, q: ReturnType<typeof etas>): Footprint {
    if (!this.prints.has(days)) this.prints.set(days, new WeakMap())
    const held = this.prints.get(days)!
    const old = held.get(e)
    if (old) return old
    const { km } = this.cells
    const size = q.size(e.mag),
      reach = cutoff(e.mag)
    const cell: number[] = [],
      part: number[] = [],
      far: number[] = []
    let total = 0
    this.cells.near(e.lat, e.lon, Math.max(reach, 200) + km, (i, x, y, r) => {
      let v = 0
      if (r < reach + km) {
        // Average the kernel over the cell, finely where it changes fast.
        const k = r < 1.5 * km ? 6 : r < 3 * km ? 2 : 1
        for (let a = 0; a < k; a++)
          for (let b = 0; b < k; b++) {
            const r2 = (x + ((a + 0.5) / k - 0.5) * km) ** 2 + (y + ((b + 0.5) / k - 0.5) * km) ** 2
            if (r2 < reach * reach) v += q.spread(r2, size) / (k * k)
          }
      }
      total += v
      cell.push(i)
      part.push(v)
      far.push(r)
    })
    const inside = q.inside(e.mag, size)
    const out = {
      cell: Int32Array.from(cell),
      part: Float32Array.from(part, (v) => (total > 0 ? (v / total) * inside : 0)),
      r: Float32Array.from(far),
    }
    held.set(e, out)
    return out
  }

  /** Forecast the `days` after `issue`. Later events are ignored. */
  at(issue: number, shocks: Shock[], days: number): Outlook {
    const { cells, model } = this
    const setting = model.horizons.find((h) => h.days === days)
    if (!setting) throw new Error('No forecast for ' + days + ' days')
    const q = etas(setting.parameters, model.minimum_magnitude)
    const n = cells.n
    const quiet = Float64Array.from(this.share, (s) => q.mu * s * days)
    const sum = new Float64Array(n),
      far = new Float64Array(n)
    const month = new Float64Array(n),
      year = new Float64Array(n),
      top = new Float64Array(n)
    const last = new Float64Array(n).fill(model.memory_days)
    for (const e of shocks) {
      const age = issue - e.time
      if (age <= 0 || age > model.memory_days || e.mag < model.minimum_magnitude) continue
      const size = q.size(e.mag)
      const born = q.own(e.mag) * (q.omori(age + days) - q.omori(age))
      const { cell, part, r } = this.footprint(e, days, q)
      for (let k = 0; k < cell.length; k++) {
        const i = cell[k],
          v = part[k] * born
        sum[i] += v
        if (!setting.surface) continue
        far[i] += v * Math.log1p((r[k] * r[k]) / size)
        if (r[k] < 200 && age < 365) {
          const w = Math.exp(-0.5 * (r[k] / 50) ** 2)
          year[i] += w
          if (age < 30) month[i] += w
        }
        if (r[k] < 100) {
          last[i] = Math.min(last[i], age)
          if (age < 1095) top[i] = Math.max(top[i], e.mag - 4.5)
        }
      }
    }
    const rate = new Float64Array(n)
    const x = new Float64Array(model.features.length)
    const column = (name: string) => model.features.indexOf(name)
    const live = ['triggered share', 'past month', 'past year', 'quiet time', 'largest recent', 'reach'].map(column)
    for (let i = 0; i < n; i++) {
      const base = quiet[i] + sum[i]
      if (!setting.surface) {
        rate[i] = base
        continue
      }
      model.fixed.forEach((c, k) => (x[c] = this.maps[k][i]))
      const now = [Math.log1p(sum[i] / quiet[i]), Math.log1p(month[i]), Math.log1p(year[i]), Math.log1p(last[i]), top[i], far[i] / base]
      live.forEach((c, k) => (x[c] = now[k]))
      rate[i] = base * Math.exp(lift(setting.surface, x))
    }
    return { issue, days, rate, usual: quiet }
  }

  /** Share of M5+ earthquakes at or above a listed magnitude. */
  larger(magnitude: number) {
    const found = this.model.sizes.find((s) => s.magnitude === magnitude)
    if (!found) throw new Error('No size share for M' + magnitude)
    return found.share
  }

  /** The size that the largest of `expected` M5+ earthquakes tops half the time. */
  largest(expected: number, usual = expected, bunch = 1) {
    const { sizes } = this.model
    if (arrivals(expected, usual, 1, bunch) < Math.LN2) return
    let [low, goal] = [0, 1]
    for (let k = 0; k < 40; k++) {
      const mid = (low + goal) / 2
      if (arrivals(expected, usual, mid, bunch) < Math.LN2) low = mid
      else goal = mid
    }
    for (let i = 1; i < sizes.length; i++) {
      const [a, b] = [sizes[i - 1], sizes[i]]
      if (goal > a.share || goal < b.share) continue
      const t = Math.log(a.share / goal) / Math.log(a.share / b.share)
      return a.magnitude + t * (b.magnitude - a.magnitude)
    }
  }
}

/** Chance of one or more events when `expected` separate ones are due. */
export const chance = (expected: number) => -Math.expm1(-expected)

/** Separate arrivals behind an expected count. Aftershocks come in bunches of
 * about `bunch`, so ten expected ones hold fewer than ten chances to see any.
 * With only a `share` of them large enough to count, bunches thin out too. */
export function arrivals(expected: number, usual: number, share = 1, bunch = 1) {
  const quiet = Math.min(expected, usual)
  return share * (quiet + (expected - quiet) / (1 + (bunch - 1) * share))
}

export interface Spot {
  cell: number
  lat: number
  lon: number
  expected: number
  usual: number
}
/** Separate circles that hold the most expected events, best first. */
export function hotspots(cells: Cells, f: Outlook, km: number, n: number): Spot[] {
  const left = Float64Array.from(f.rate)
  const out: Spot[] = []
  // A circle cannot hold more than its busiest cell suggests, so only cells
  // near the top of the list need a full sum.
  const order = Array.from(left.keys()).sort((a, b) => left[b] - left[a]).slice(0, 4000)
  const sum = (cell: number, from: Float64Array) => {
    let total = 0
    cells.near(cells.lat[cell], cells.lon[cell], km, (i) => (total += from[i]))
    return total
  }
  const held = new Map(order.map((cell) => [cell, sum(cell, left)]))
  while (out.length < n) {
    let best = -1,
      most = 0
    for (const [cell, v] of held) if (left[cell] > 0 && v > most) [best, most] = [cell, v]
    if (best < 0) break
    const [lat, lon] = [cells.lat[best], cells.lon[best]]
    out.push({ cell: best, lat, lon, expected: most, usual: sum(best, f.usual) })
    cells.near(lat, lon, km, (i) => (left[i] = 0))
    // Only circles that overlap the chosen one have changed.
    cells.near(lat, lon, 2 * km + cells.km, (i) => {
      if (held.has(i)) held.set(i, sum(i, left))
    })
  }
  return out
}
