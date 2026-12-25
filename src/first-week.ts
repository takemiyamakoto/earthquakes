// The first-week design of docs/soon.md in the browser. This mirrors
// research/soon and knows nothing about the page. Only events before the issue
// time are read, and depth is never needed.
//
// research/first-week writes down what every earthquake had shown by a cut
// shortly before the end of the record. Everything later follows from here.
// What an earthquake has learned from its sequence is the same in every cell,
// so one number each, spread over the cells it reaches, makes the whole map.
import { R, rad } from './catalog.ts'
import { Cells, cutoff, type Outlook, type Shock } from './outlook.ts'

/** Earthquakes below this only trigger. The rest are counted by features too. */
export const LESS = 4.75
const LARGE = 6
const MEMORY = 3650
/** Smaller shares of an earthquake are dropped, as in learn.rs. */
const FAINT = 1e-3
/** Days that the two recent records look back, and their prior shapes. */
const OWN = { days: 30, shape: 0.01 }
const CLAN = { days: 7, shape: 1 }

interface Law {
  size: number
  a: number
  b: number
  width: number
  thin: number
  usual: number
}
interface Bundle {
  columns: number[]
  edges: number[][]
  forests: { bias: number; trees: number; nodes: number }[]
}
interface Part {
  /** Whether it reads recent records on top of totals. */
  recent: boolean
  pace: number[]
  forests: { averaged: 'counts' | 'logs'; step: number; sets: Bundle[] }
}
export interface FirstWeekModel {
  bands: number
  /** Times are days since 1970. Stored ones count from `base`. */
  base: number
  cut: number
  through: number
  /** Days for which small earthquakes are remembered. */
  fade: number
  floor: number
  law: Law
  /** Stored earthquakes before the cut, and all of them. */
  events: [number, number]
  maps: [number, number][]
  ratio: [number, number]
  horizons: { days: number; x: number[]; level: number; shown: [number, number][]; parts: Part[] }[]
}

/** Standard normal distribution function, to about 1e-7. */
export function normal(z: number) {
  const x = Math.abs(z) / Math.SQRT2
  const t = 1 / (1 + 0.5 * x)
  const terms = [-1.26551223, 1.00002368, 0.37409196, 0.09678418, -0.18628806, 0.27886807, -1.13520398, 1.48851587, -0.82215223, 0.17087277]
  const tail = 0.5 * t * Math.exp(terms.reduceRight((sum, c) => sum * t + c, 0) - x * x)
  return z > 0 ? 1 - tail : tail
}
/** Share of aftershocks still to come at age s. */
const left = (c: number, p: number, s: number) => (s <= 0 ? 1 : Math.exp(-p * Math.log1p(s / c)))

/** What the record misses after large earthquakes, as in gap.rs. */
export class Gap {
  law: Law
  floor: number
  private always: number
  private whole: number
  constructor(law: Law, floor: number) {
    this.law = law
    this.floor = floor
    // Below M4.4 many go unrecorded at any time. That is not a gap.
    this.always = floor < 4.4 ? law.usual : -Infinity
    this.whole = this.share(this.always)
  }
  /** Share of earthquakes from the floor up that is recorded, when those of
   * size `mu` are seen half the time. */
  private share(mu: number) {
    const { width, thin } = this.law
    const d = (mu - this.floor) / width,
      z = thin * width
    return d < -6 ? 1 : normal(-d) + Math.exp(-thin * (mu - this.floor) + 0.5 * z * z) * normal(d - z)
  }
  /** Magnitude seen half the time, s days after an earthquake of size m. */
  blind(m: number, s: number) {
    return this.law.size * m - this.law.a - this.law.b * Math.log10(Math.max(s, 1e-5))
  }
  /** Days until an earthquake hides nothing more. */
  lasts(m: number) {
    const { size, a, b, width } = this.law
    return Math.min(20, 10 ** ((size * m - a - this.floor + 2.5 * width) / b))
  }
  recorded(mu: number) {
    return this.share(Math.max(this.always, mu)) / this.whole
  }
}
const hides = (m: number) => 30 + 2 * 10 ** (0.5 * m - 1.8)

const STEPS = 40
const soonest = 1e-5,
  span = 4e6
/** Share of an earthquake's offspring that struck by each age unrecorded. */
function missing(gap: Gap, hiding: [ago: number, m: number][], c: number, p: number) {
  const out = new Float32Array(STEPS + 2)
  let sum = 0,
    before = 1,
    from = 0
  for (let k = 0; k <= STEPS; k++) {
    const to = soonest * span ** (k / STEPS)
    const now = left(c, p, to)
    const middle = Math.max(Math.sqrt(from * to), 0.3 * to)
    let mu = -Infinity
    for (const [ago, m] of hiding) mu = Math.max(mu, gap.blind(m, ago + middle))
    sum += (before - now) * (1 - gap.recorded(mu))
    out[k + 1] = sum
    before = now
    from = to
  }
  return out
}
function missed(table: Float32Array | undefined, s: number) {
  if (!table || s <= 0) return 0
  const at = Math.max(0, Math.min(STEPS + 1, 1 + (Math.log(s / soonest) / Math.log(span)) * STEPS))
  const i = Math.min(STEPS, Math.floor(at))
  return table[i] * (1 - at + i) + table[i + 1] * (at - i)
}

/** Lists of numbers that can grow. */
class Pile<T extends Float32Array | Uint32Array> {
  all: T
  n = 0
  constructor(all: T) {
    this.all = all
  }
  push(v: number) {
    if (this.n === this.all.length) {
      const next = new (this.all.constructor as new (n: number) => T)(2 * this.n)
      next.set(this.all)
      this.all = next
    }
    this.all[this.n++] = v
  }
}

/** Features count M4.8+ out to 200 km. Small earthquakes reach less far. */
const reach = (m: number) => (m < LESS ? cutoff(m) : Math.max(cutoff(m), 200))
/** Steps in the tables of distance and of time. */
const NEAR = 1024,
  LATE = 768
const EAGER = 1e-4
const [early, late] = [Math.log(EAGER), Math.log(MEMORY + 1)]

/** Earthquakes in time order, with every cell that each can reach. */
class Table {
  n: number
  /** Number of the first one. */
  first: number
  time: Float64Array
  mag: Float64Array
  home: Int32Array
  points: Float64Array
  /** Where each one's cells start. */
  start: Uint32Array
  cell: Uint32Array
  r: Float32Array
  /** Offsets of the cell in km, for the average over it. */
  private x: Float32Array
  private y: Float32Array
  /** For each cell, the earthquakes that reach it, in time order. */
  from: Uint32Array
  who: Uint32Array
  slot: Uint32Array
  private km: number
  constructor(cells: Cells, list: Shock[], first = 0) {
    this.n = list.length
    this.first = first
    this.km = cells.km
    this.time = Float64Array.from(list, (e) => e.time)
    this.mag = Float64Array.from(list, (e) => e.mag)
    this.home = Int32Array.from(list, (e) => cells.index(e.lat, e.lon))
    this.points = new Float64Array(3 * this.n)
    this.start = new Uint32Array(this.n + 1)
    const cell = new Pile(new Uint32Array(1 << 16))
    const [r, x, y] = [0, 1, 2].map(() => new Pile(new Float32Array(1 << 16)))
    list.forEach((e, i) => {
      const c = Math.cos(e.lat * rad)
      this.points.set([c * Math.cos(e.lon * rad), c * Math.sin(e.lon * rad), Math.sin(e.lat * rad)], 3 * i)
      cells.near(e.lat, e.lon, reach(e.mag) + cells.km, (k, east, north, far) => {
        cell.push(k)
        r.push(far)
        x.push(east)
        y.push(north)
      })
      this.start[i + 1] = cell.n
    })
    ;[this.cell, this.r, this.x, this.y] = [cell.all.slice(0, cell.n), r.all.slice(0, r.n), x.all.slice(0, x.n), y.all.slice(0, y.n)]
    this.from = new Uint32Array(cells.n + 1)
    for (const k of this.cell) this.from[k + 1]++
    for (let k = 0; k < cells.n; k++) this.from[k + 1] += this.from[k]
    const next = this.from.slice()
    this.who = new Uint32Array(cell.n)
    this.slot = new Uint32Array(cell.n)
    for (let i = 0; i < this.n; i++)
      for (let s = this.start[i]; s < this.start[i + 1]; s++) {
        const at = next[this.cell[s]]++
        this.who[at] = i
        this.slot[at] = s
      }
  }
  /** Share of each earthquake's offspring that falls in each of its cells. */
  parts(q: Physics) {
    const out = new Float32Array(this.cell.length)
    const tables = new Map<number, Float32Array>()
    const { km } = this
    for (let i = 0; i < this.n; i++) {
      const m = this.mag[i],
        far = cutoff(m),
        size = q.size(m)
      let table = tables.get(m)
      if (!table) {
        table = Float32Array.from({ length: NEAR + 2 }, (_, k) => Math.exp(-(q.q + 1) * Math.log1p((far * (k / NEAR) ** 2) ** 2 / size)))
        tables.set(m, table)
      }
      let total = 0
      const [a, z] = [this.start[i], this.start[i + 1]]
      for (let s = a; s < z; s++) {
        const r = this.r[s]
        if (r >= far + km) continue
        // Average the kernel over the cell, finely where it changes fast.
        const k = r < 1.5 * km ? 6 : r < 3 * km ? 2 : 1
        let v = 0
        for (let u = 0; u < k; u++) {
          const dx = this.x[s] + ((u + 0.5) / k - 0.5) * km
          for (let w = 0; w < k; w++) {
            const dy = this.y[s] + ((w + 0.5) / k - 0.5) * km
            const r2 = dx * dx + dy * dy
            if (r2 >= far * far) continue
            const at = Math.sqrt(Math.sqrt(r2) / far) * NEAR
            const n = at | 0
            v += table[n] + (at - n) * (table[n + 1] - table[n])
          }
        }
        out[s] = v / (k * k)
        total += out[s]
      }
      const scale = total > 0 ? q.inside(m) / total : 0
      for (let s = a; s < z; s++) out[s] *= scale
    }
    return out
  }
}

/** The fits of engine.rs. Those that the design leaves at zero are left out. */
interface Physics {
  c: number
  p: number
  q: number
  mu: number
  mix: number[]
  own: (m: number, depth: number) => number
  size: (m: number) => number
  inside: (m: number) => number
}
function physics(x: number[]): Physics {
  const size = (m: number) => Math.exp(2 * x[5] + x[6] * (m - 5))
  const q = Math.exp(x[7])
  const mix = [1, Math.exp(x[12]), Math.exp(x[13]), Math.exp(x[18])]
  const total = mix.reduce((a, b) => a + b)
  return {
    c: Math.exp(x[3]),
    p: Math.exp(x[4]),
    q,
    mu: Math.exp(x[0]),
    mix: mix.map((v) => v / total),
    own: (m, depth) => Math.exp(x[1] + x[2] * (m - 5) + (x[10] * (depth - 3.7)) / 0.7 + (m < LESS ? x[14] + x[15] * (m - LESS) : 0)),
    size,
    inside: (m) => 1 - Math.exp(-q * Math.log1p(cutoff(m) ** 2 / size(m))),
  }
}

/** Likely parents of each earthquake, with their shares. */
interface Links {
  start: Uint32Array
  of: Uint32Array
  share: Float32Array
}
/** What one window needs of each earthquake, whatever the issue time. */
interface Traits {
  part: Float32Array
  own: Float64Array
  /** How much of each earthquake goes to parents that are known here. The rest
   * is the background's, or that of parents too old to be stored. */
  known: Float64Array
  links: Links
  /** Offspring that a gap hid, of all sizes and then of M4.8+. */
  hidden: [Float32Array | undefined, Float32Array | undefined][]
}
/** Trees four deep, all alike: columns and cuts of 15 nodes, then 16 leaves. */
interface Woods {
  columns: number[]
  edges: Float64Array[]
  /** Names the bins, which sets may share. */
  bins: string
  column: Uint8Array
  cut: Uint8Array
  leaf: Float32Array
  forests: { bias: number; from: number; to: number }[]
}
interface Window {
  days: number
  level: number
  q: Physics
  parts: { recent: boolean; pace: number[]; averaged: 'counts' | 'logs'; sets: Woods[] }[]
  /** Up to the cut: how much of each earthquake goes to stored parents, and
   * its offspring of M4.8+ and smaller ones so far. */
  known: Float64Array
  born: [Float64Array, Float64Array]
  /** Expected background events a day in each cell, before learning. */
  quiet: Float64Array
  old: Traits
  fresh?: { table: Table; traits: Traits }
  /** The last bins and factors of each part by use, because few change. */
  held: Map<string, { bins: Uint8Array[]; up: Float32Array }>
}

/** Read `n` numbers of 16 bits between limits. */
function numbers(view: DataView, at: number, n: number, [low, high]: [number, number], log = false) {
  return Float64Array.from({ length: n }, (_, i) => {
    const v = low + ((high - low) * view.getUint16(at + 2 * i, true)) / 65535
    return log ? Math.exp(v) : v
  })
}
/** Offspring that were none when stored. */
const some = (v: Float64Array) => v.map((x) => (x < 1.001e-4 ? 0 : x))

/** Lay out trees so that four steps always end at a leaf. */
function grow(view: DataView, at: number, { columns, edges, forests }: Bundle, step: number): [Woods, number] {
  const trees = forests.reduce((a, f) => a + f.trees, 0)
  const [column, cut] = [new Uint8Array(15 * trees), new Uint8Array(15 * trees)]
  const leaf = new Float32Array(16 * trees)
  let tree = 0
  const list: Woods['forests'] = []
  for (const f of forests) {
    const from = tree
    const end = at + 3 * f.nodes
    while (at < end) {
      let last = 0
      const place = (node: number, spot: number) => {
        const byte = at + 3 * node
        const child = view.getUint8(byte)
        last = Math.max(last, node)
        if (spot >= 15) {
          leaf[16 * tree + spot - 15] = view.getInt16(byte + 1, true) * step
          return
        }
        // Below an early leaf every cell turns left, because no bin tops 255.
        column[15 * tree + spot] = child ? view.getUint8(byte + 1) : 0
        cut[15 * tree + spot] = child ? view.getUint8(byte + 2) : 255
        place(child || node, 2 * spot + 1)
        if (child) place(child + 1, 2 * spot + 2)
      }
      place(0, 0)
      at += 3 * (last + 1)
      tree++
    }
    if (at !== end || tree - from !== f.trees) throw new Error('The forests do not match the model')
    list.push({ bias: f.bias, from, to: tree })
  }
  return [{ columns, edges: edges.map((e) => Float64Array.from(e)), bins: JSON.stringify([columns, edges]), column, cut, leaf, forests: list }, at]
}

/** Bits of a byte, spread out to the lowest bit of eight groups of four. */
const spread = Int32Array.from({ length: 256 }, (_, byte) => {
  let out = 0
  for (let k = 0; k < 8; k++) out |= ((byte >> k) & 1) << (4 * k)
  return out
})
/** Mean log of some forests at chosen cells. `bins` holds a row per cell.
 *
 * 32 cells go through a tree together. One number holds, for a column and a
 * cut, which of them lie above it. Four such numbers then say at which of 16
 * leaves each cell ends, without a branch. */
export function logs(w: Woods, bins: Uint8Array, chosen: Uint32Array) {
  const { column, cut, leaf } = w
  const wide = w.columns.length
  const out = new Float64Array(chosen.length)
  const node = Uint16Array.from(column, (c, i) => 256 * c + cut[i])
  // A cell with bin b lies above every cut below b, and never above 255.
  const above = new Int32Array(256 * wide)
  const highest = w.edges.map((e) => e.length)
  const sum = new Float64Array(32)
  for (let a = 0; a < chosen.length; a += 32) {
    const n = Math.min(32, chosen.length - a)
    above.fill(0)
    for (let c = 0; c < wide; c++) {
      const row = 256 * c
      for (let k = 0; k < n; k++) {
        const bin = bins[chosen[a + k] * wide + c]
        if (bin) above[row + bin - 1] |= 1 << k
      }
      for (let b = highest[c] - 1; b > 0; b--) above[row + b - 1] |= above[row + b]
    }
    for (const f of w.forests) {
      sum.fill(f.bias)
      for (let t = f.from; t < f.to; t++) {
        const o = 15 * t,
          l = 16 * t
        const p = above[node[o]]
        const q = (p & above[node[o + 2]]) | (~p & above[node[o + 1]])
        const r = (p & ((q & above[node[o + 6]]) | (~q & above[node[o + 5]]))) | (~p & ((q & above[node[o + 4]]) | (~q & above[node[o + 3]])))
        const high = (q & ((r & above[node[o + 14]]) | (~r & above[node[o + 13]]))) | (~q & ((r & above[node[o + 12]]) | (~r & above[node[o + 11]])))
        const low = (q & ((r & above[node[o + 10]]) | (~r & above[node[o + 9]]))) | (~q & ((r & above[node[o + 8]]) | (~r & above[node[o + 7]])))
        const s = (p & high) | (~p & low)
        for (let k = 0; k < n; k += 8) {
          const at = (spread[(p >>> k) & 255] << 3) | (spread[(q >>> k) & 255] << 2) | (spread[(r >>> k) & 255] << 1) | spread[(s >>> k) & 255]
          sum[k] += leaf[l + (at & 15)]
          sum[k + 1] += leaf[l + ((at >>> 4) & 15)]
          sum[k + 2] += leaf[l + ((at >>> 8) & 15)]
          sum[k + 3] += leaf[l + ((at >>> 12) & 15)]
          sum[k + 4] += leaf[l + ((at >>> 16) & 15)]
          sum[k + 5] += leaf[l + ((at >>> 20) & 15)]
          sum[k + 6] += leaf[l + ((at >>> 24) & 15)]
          sum[k + 7] += leaf[l + (at >>> 28)]
        }
      }
      for (let k = 0; k < n; k++) out[a + k] += Math.max(-3, Math.min(3, sum[k])) / w.forests.length
    }
  }
  return out
}

export class FirstWeek {
  cells: Cells
  model: FirstWeekModel
  /** Stored earthquakes after the cut. USGS may have better copies by now. */
  later: Shock[]
  private maps: Float64Array[]
  private old: Table
  private oldRatio: Float64Array
  private fresh?: Table
  private freshRatio = new Float64Array(0)
  private windows = new Map<number, Window>()
  private gaps: [Gap, Gap]
  constructor(model: FirstWeekModel, bytes: Uint8Array) {
    this.model = model
    this.cells = new Cells(model.bands)
    const { n } = this.cells
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
    const [before, all] = model.events
    if (bytes.length !== 2 * n * model.maps.length + 14 * all + 2 * before) throw new Error('The first-week maps do not match the model')
    this.maps = model.maps.map((limits, k) => numbers(view, 2 * n * k, n, limits))
    const at = 2 * n * model.maps.length
    const list = Array.from({ length: all }, (_, i) => ({
      time: model.base + view.getUint32(at + 4 * i, true) / 864_000,
      lat: view.getInt32(at + 4 * (all + i), true) / 1e4,
      lon: view.getInt32(at + 4 * (2 * all + i), true) / 1e4,
      mag: view.getUint16(at + 12 * all + 2 * i, true) / 100,
    }))
    this.later = list.slice(before)
    this.old = new Table(this.cells, list.slice(0, before))
    this.oldRatio = numbers(view, at + 14 * all, before, model.ratio)
    this.gaps = [new Gap(model.law, model.floor), new Gap(model.law, LESS)]
  }
  /** Whether a time window's forests have been given. */
  ready = (days: number) => this.windows.has(days)
  /** Add one time window's file. */
  add(days: number, bytes: Uint8Array) {
    const setting = this.model.horizons.find((h) => h.days === days)
    if (!setting) throw new Error('No first-week forecast for ' + days + ' days')
    const n = this.old.n
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
    const [known, large, small] = setting.shown.map((limits, k) => numbers(view, 2 * n * k, n, limits, k > 0))
    let at = 6 * n
    const parts = setting.parts.map(({ recent, pace, forests }) => ({
      recent,
      pace,
      averaged: forests.averaged,
      sets: forests.sets.map((set) => {
        const [woods, next] = grow(view, at, set, forests.step)
        at = next
        return woods
      }),
    }))
    if (at !== bytes.length) throw new Error('The first-week forests do not match the model')
    const q = physics(setting.x)
    const quiet = new Float64Array(this.cells.n)
    // Maps store ln(share x cells + 0.001), as forests read them.
    q.mix.forEach((w, k) => {
      for (let i = 0; i < quiet.length; i++) quiet[i] += (q.mu * w * (Math.exp(this.maps[k][i]) - 1e-3)) / quiet.length
    })
    const window: Window = { days, level: setting.level, q, parts, known, born: [some(large), some(small)], quiet, old: null!, held: new Map() }
    window.old = this.traits(window, this.old, [])
    this.windows.set(days, window)
  }

  /** Take what happened after the cut. Magnitudes from 4.75 to 4.79 are in
   * neither table that the design was fitted to. */
  tell(shocks: Shock[]) {
    const { cut } = this.model
    const list = shocks.filter((e) => e.time >= cut && ((e.mag >= 4 && e.mag < LESS) || e.mag >= 4.8)).sort((a, b) => a.time - b.time)
    const same = this.fresh && this.fresh.n === list.length && list.every((e, i) => e.time === this.fresh!.time[i] && e.mag === this.fresh!.mag[i] && this.cells.index(e.lat, e.lon) === this.fresh!.home[i])
    if (same) return
    this.fresh = new Table(this.cells, list, this.old.n)
    this.freshRatio = this.survey(this.fresh)
  }

  /** Small earthquakes recorded for each larger one, over the whole Earth in
   * the year before a time. Only whole days that have ended count. */
  private world() {
    const tables = [this.old, this.fresh!]
    const first = Math.floor(this.model.cut) - 1100
    const days: [number, number][] = [[0, 0]]
    for (const t of tables)
      for (let i = 0; i < t.n; i++) {
        const at = Math.floor(t.time[i]) - first + 1
        if (at < 1) continue
        while (days.length <= at) days.push([0, 0])
        days[at][t.mag[i] < LESS ? 0 : 1]++
      }
    for (let i = 1; i < days.length; i++) for (const k of [0, 1]) days[i][k] += days[i - 1][k]
    const at = (time: number) => days[Math.max(0, Math.min(days.length - 1, Math.floor(time) - first))]
    return (time: number) => {
      const [a, b] = [at(time - 365), at(time)]
      return (b[0] - a[0] + 100) / (b[1] - a[1] + 100)
    }
  }
  /** The same near each earthquake when it struck, shrunk toward the world. */
  private survey(table: Table) {
    const world = this.world()
    return Float64Array.from(table.time, (time, j) => {
      const near = [0, 0]
      const cell = table.home[j]
      for (const t of [this.old, table])
        for (let k = t.from[cell]; k < t.from[cell + 1]; k++) {
          const i = t.who[k]
          if (t.time[i] >= time) break
          if (t.time[i] >= time - 1095 && t.r[t.slot[k]] < 150) near[t.mag[i] < LESS ? 0 : 1]++
        }
      return Math.log((near[0] + 15 * world(time)) / (near[1] + 15))
    })
  }

  /** What one window needs of the earthquakes in a table, given the tables
   * before it. */
  private traits(w: Window, table: Table, before: { table: Table; traits: Traits }[]): Traits {
    const { q } = w
    const part = table.parts(q)
    const own = Float64Array.from(table.mag, (m, i) => q.own(m, this.maps[4][table.home[i]]))
    // Aftershocks a day at each age, as a share of all to come.
    const pulse = Float64Array.from({ length: LATE + 2 }, (_, i) => {
      const s = Math.exp(early + ((late - early) * i) / LATE) - EAGER
      return (q.p / (q.c + s)) * left(q.c, q.p, s)
    })
    const scale = LATE / (late - early)
    const sources = [...before, { table, traits: { part, own } }]
    const start = new Uint32Array(table.n + 1)
    const known = new Float64Array(table.n)
    const [of, share] = [new Pile(new Uint32Array(1 << 16)), new Pile(new Float32Array(1 << 16))]
    let [who, rate] = [new Uint32Array(1 << 12), new Float64Array(1 << 12)]
    for (let j = 0; j < table.n; j++) {
      const [cell, time] = [table.home[j], table.time[j]]
      let sum = 0,
        n = 0
      for (const { table: t, traits } of sources) {
        const end = t.from[cell + 1]
        if (n + end - t.from[cell] > who.length) {
          const room = 2 * (n + end - t.from[cell])
          const [a, b] = [new Uint32Array(room), new Float64Array(room)]
          a.set(who)
          b.set(rate)
          ;[who, rate] = [a, b]
        }
        for (let k = t.from[cell]; k < end; k++) {
          const i = t.who[k]
          const age = time - t.time[i]
          if (age <= 0) break
          if (age > (t.mag[i] < LESS ? this.model.fade : MEMORY)) continue
          const at = (Math.log(age + EAGER) - early) * scale
          const l = at | 0
          const v = traits.own[i] * traits.part[t.slot[k]] * (pulse[l] + (at - l) * (pulse[l + 1] - pulse[l]))
          sum += v
          who[n] = t.first + i
          rate[n++] = v
        }
      }
      // Shares must never add up to more than one, or records passed along a
      // long sequence would grow without end.
      known[j] = table === this.old ? w.known[j] : sum / (sum + w.quiet[cell])
      // Neighbors may all have died out, which leaves nothing to share.
      for (let k = 0; k < n && sum > 0; k++) {
        const v = (known[j] * rate[k]) / sum
        if (v <= FAINT) continue
        of.push(who[k])
        share.push(v)
      }
      start[j + 1] = of.n
    }
    return { part, own, known, links: { start, of: of.all, share: share.all }, hidden: this.hidden(q, table, before.map((b) => b.table)) }
  }

  /** Offspring that large earthquakes hid, for each one struck soon after. */
  private hidden(q: Physics, table: Table, before: Table[]) {
    const loud: [time: number, m: number, x: number, y: number, z: number][] = []
    for (const t of [...before, table])
      for (let i = 0; i < t.n; i++) if (t.mag[i] >= LARGE) loud.push([t.time[i], t.mag[i], t.points[3 * i], t.points[3 * i + 1], t.points[3 * i + 2]])
    let first = 0
    return Array.from({ length: table.n }, (_, i): Traits['hidden'][0] => {
      const [time, m] = [table.time[i], table.mag[i]]
      while (first < loud.length && loud[first][0] < time - 20) first++
      const near: [number, number][] = []
      for (let k = first; k < loud.length && loud[k][0] < time; k++) {
        const [t, size, x, y, z] = loud[k]
        const d = x * table.points[3 * i] + y * table.points[3 * i + 1] + z * table.points[3 * i + 2]
        if (R * Math.acos(Math.min(1, d)) < hides(size)) near.push([time - t, size])
      }
      return this.gaps.map((gap) => {
        const hiding = near.filter(([ago, size]) => ago < gap.lasts(size))
        if (m >= LARGE) hiding.push([0, m])
        return hiding.length ? missing(gap, hiding, q.c, q.p) : undefined
      }) as Traits['hidden'][0]
    })
  }

  /** Forecast the `days` after `issue`. Later events are ignored. Forests are
   * slow, so each `use` keeps its last answer for cells that have not moved.
   * Cells left out of `only` get the physics without forests. */
  at(issue: number, days: number, { use = '', only }: { use?: string; only?: ArrayLike<number> } = {}): Outlook {
    const w = this.windows.get(days)
    if (!w) throw new Error('No first-week forecast for ' + days + ' days')
    if (issue < this.model.cut) throw new Error('The first-week forecast starts later')
    if (!this.fresh) this.tell(this.later)
    const fresh = this.fresh!
    if (w.fresh?.table !== fresh) w.fresh = { table: fresh, traits: this.traits(w, fresh, [{ table: this.old, traits: w.old }]) }
    const sources = [
      { table: this.old, traits: w.old, ratio: this.oldRatio },
      { table: fresh, traits: w.fresh.traits, ratio: this.freshRatio },
    ]
    const { c, p, size } = w.q
    const n = this.old.n + fresh.n

    // What each earthquake has shown: offspring of M4.8+ on record and due,
    // then smaller ones. Each list ends with those struck since the issue.
    const tally = () => [0, 1, 2, 3].map(() => new Float64Array(n))
    const [all, month, week] = [tally(), tally(), tally()]
    for (const k of [0, 1]) all[2 * k].set(w.born[k])
    const alive = new Uint8Array(n)
    const due = new Float64Array(n)
    const few = 10 ** (this.model.floor - LESS)
    for (const { table: t, traits, ratio } of sources)
      for (let i = 0; i < t.n && t.time[i] < issue; i++) {
        const k = t.first + i,
          age = issue - t.time[i]
        const small = t.mag[i] < LESS ? 2 : 0
        for (const [tally, since] of [[all, t === fresh ? Infinity : 0], [month, OWN.days], [week, CLAN.days]] as const) {
          if (age > since) continue
          for (let s = traits.links.start[i]; s < traits.links.start[i + 1]; s++) tally[small][traits.links.of[s]] += traits.links.share[s]
        }
        if (age > (small ? this.model.fade : MEMORY)) continue
        alive[k] = 1
        const own = traits.own[i]
        const [hidden, above] = traits.hidden[i]
        const record = few * (1 + Math.exp(ratio[i]))
        const owed = (age: number) => {
          const come = 1 - left(c, p, age)
          const large = own * few * Math.max(0, come - missed(above, age))
          return [large, Math.max(0, own * record * Math.max(0, come - missed(hidden, age)) - large)]
        }
        const now = owed(age)
        ;[all[1][k], all[3][k]] = now
        for (const [tally, days] of [[month, OWN.days], [week, CLAN.days]] as const) {
          const then = days < age ? owed(age - days) : [0, 0]
          tally[1][k] = Math.max(0, now[0] - then[0])
          tally[3][k] = Math.max(0, now[1] - then[1])
        }
        due[k] = own * (left(c, p, age) - left(c, p, age + days))
      }
    // Learning reads only the record of earthquakes that still count.
    for (const tally of [all, month, week]) for (const k of [0, 2]) for (let i = 0; i < n; i++) if (!alive[i]) tally[k][i] = 0
    if (w.parts.some((p) => p.recent)) this.clan(week, sources)

    const cells = this.cells.n
    const read = w.parts.map((part) => {
      const e = part.pace.map(Math.exp)
      const v = part.recent ? e[7] : 1
      // Log of what learning makes of each earthquake's productivity.
      const grown = Float64Array.from(due, (_, i) => {
        if (!alive[i]) return 0
        let f = Math.log((e[0] + all[0][i] + v * all[2][i]) / (e[0] + e[1] * (all[1][i] + v * all[3][i])))
        if (!part.recent) return f
        for (const [tally, { shape }, power] of [[month, OWN, part.pace[5]], [week, CLAN, part.pace[6]]] as const) {
          const [born, owed] = [tally[0][i] + v * tally[2][i], tally[1][i] + v * tally[3][i]]
          if (born + owed > 0) f += power * Math.log((shape + born) / (shape + Math.exp(f) * e[1] * owed))
        }
        return f
      })
      // Large ones send part of theirs to where their offspring struck.
      const sent = new Float64Array(n)
      for (const { table: t, traits } of sources)
        for (let i = 0; i < t.n && t.time[i] < issue; i++) {
          const k = t.first + i
          if (!alive[k]) continue
          const round = t.mag[i] >= LARGE ? e[2] / (e[2] + all[0][k] + all[2][k]) : 1
          sent[k] += due[k] * Math.exp(grown[k]) * round
          for (let s = traits.links.start[i]; s < traits.links.start[i + 1]; s++) {
            const from = traits.links.of[s]
            const size = from < this.old.n ? this.old.mag[from] : fresh.mag[from - this.old.n]
            if (size < LARGE || !alive[from]) continue
            sent[k] += (traits.links.share[s] * due[from] * Math.exp(grown[from])) / (e[2] + all[0][from] + all[2][from])
          }
        }
      return { up: e[3], base: e[4], level: part.recent ? part.pace[3] : 0, grown, sent, rate: new Float64Array(cells), mean: new Float64Array(cells) }
    })

    const field = () => new Float64Array(cells)
    const [sum, far, big, aged, over] = [field(), field(), field(), field(), field()]
    const near = [1, 7, 30, 365, MEMORY].map((days) => ({ days, sum: field() }))
    const little = [1, 7, 30].map((days) => ({ days, sum: field() }))
    const counted = [field(), field()]
    const [last, top] = [field().fill(MEMORY), field()]
    for (const { table: t, traits } of sources)
      for (let i = 0; i < t.n && t.time[i] < issue; i++) {
        const k = t.first + i
        if (!alive[k]) continue
        const m = t.mag[i],
          age = issue - t.time[i],
          small = m < LESS
        const [d, scale, slow] = [due[k], 1 / size(m), Math.log1p(age)]
        const [a, b] = [read[0], read[read.length - 1]]
        const [sentA, sentB, grownA, grownB] = [a.sent[k], b.sent[k], d * a.grown[k], d * b.grown[k]]
        const recent = !small || age < 30
        for (let s = t.start[i]; s < t.start[i + 1]; s++) {
          const cell = t.cell[s],
            r = t.r[s],
            part = traits.part[s]
          if (part > 0) {
            const v = d * part
            sum[cell] += v
            far[cell] += v * Math.log1p(r * r * scale)
            aged[cell] += v * slow
            if (m >= 6.5) big[cell] += v
            a.rate[cell] += sentA * part
            a.mean[cell] += grownA * part
            if (b !== a) {
              b.rate[cell] += sentB * part
              b.mean[cell] += grownB * part
            }
          }
          if (r < 150 && age <= 1095) counted[small ? 0 : 1][cell]++
          if (!recent || (!small && r >= 200)) continue
          const v = Math.exp(-0.5 * (r / 50) ** 2)
          for (const { days, sum } of small ? little : near) if (age < days) sum[cell] += v
          if (small) continue
          over[cell] += v * (m - 4.75)
          if (r < 100 && m >= 5) {
            if (age < last[cell]) last[cell] = age
            if (age < 1095 && m - 4.5 > top[cell]) top[cell] = m - 4.5
          }
        }
      }

    const blind = field().fill(-Infinity)
    const [gap] = this.gaps
    for (const { table: t } of sources)
      for (let i = 0; i < t.n; i++) {
        const [m, age] = [t.mag[i], issue - t.time[i]]
        if (m < LARGE || age <= 0 || age > 20 || age >= gap.lasts(m)) continue
        const [x, y, z] = t.points.subarray(3 * i, 3 * i + 3)
        this.cells.near(Math.asin(z) / rad, Math.atan2(y, x) / rad, hides(m), (cell) => (blind[cell] = Math.max(blind[cell], gap.blind(m, age))))
      }

    const world = this.world()(issue)
    const { maps } = this
    const quiet = w.quiet.map((v) => v * days)
    const rate = field(),
      usual = field()
    const log = Math.log1p
    const share = 1 / read.length
    for (let i = 0; i < cells; i++) sum[i] += 1e-12
    read.forEach((part, k) => {
      for (let i = 0; i < cells; i++) {
        part.rate[i] = part.base * quiet[i] + part.up * part.rate[i]
        part.mean[i] = part.level + part.mean[i] / sum[i]
        usual[i] += share * w.level * part.base * quiet[i]
      }
      // In the order of learn.rs. Only forests of all windows read the last.
      const features: ((i: number) => number)[] = [
        (i) => log(sum[i] / quiet[i]),
        (i) => maps[0][i],
        (i) => maps[1][i],
        (i) => maps[2][i],
        (i) => maps[4][i],
        (i) => maps[5][i],
        (i) => log(near[2].sum[i]),
        (i) => log(near[3].sum[i]),
        (i) => log(last[i]),
        (i) => top[i],
        (i) => far[i] / (sum[i] + quiet[i]),
        (i) => log(near[0].sum[i]),
        (i) => log(near[1].sum[i]),
        (i) => log(near[4].sum[i]),
        (i) => part.mean[i],
        (i) => maps[6][i],
        (i) => big[i] / (sum[i] + quiet[i]),
        (i) => aged[i] / sum[i],
        (i) => (over[i] + 1.75) / (near[4].sum[i] + 5),
        (i) => Math.log(Math.max(1e-12, part.rate[i])),
        (i) => log(little[0].sum[i]),
        (i) => log(little[1].sum[i]),
        (i) => log(little[2].sum[i]),
        (i) => Math.log((counted[0][i] + 15 * world) / (counted[1][i] + 15)),
        (i) => (blind[i] > -Infinity ? -Math.log(Math.max(0.01, gap.recorded(blind[i]))) : 0),
        (i) => maps[3][i],
        () => Math.log(days),
      ]
      const up = this.factors(w, k, features, use, only)
      for (let i = 0; i < cells; i++) rate[i] += share * w.level * part.rate[i] * up[i]
    })
    return { issue, days, rate, usual }
  }

  /** Give every earthquake the record of its whole likely sequence: what the
   * first ancestors set off, weighted by shares. */
  private clan(tally: Float64Array[], sources: { table: Table; traits: Traits }[]) {
    const [old, fresh] = sources.map((s) => s.traits.links)
    const n = tally[0].length,
      first = this.old.n
    const each = (i: number, use: (parent: number, share: number) => void) => {
      const l = i < first ? old : fresh,
        k = i < first ? i : i - first
      for (let s = l.start[k]; s < l.start[k + 1]; s++) use(l.of[s], l.share[s])
    }
    for (let i = n - 1; i >= 0; i--) if (tally.some((t) => t[i] !== 0)) each(i, (p, w) => tally.forEach((t) => (t[p] += w * t[i])))
    const from = [0, 0, 0, 0]
    for (let i = 0; i < n; i++) {
      let rest = 1
      from.fill(0)
      each(i, (p, w) => {
        rest -= w
        tally.forEach((t, k) => (from[k] += w * t[p]))
      })
      tally.forEach((t, k) => (t[i] = from[k] + Math.max(0, rest) * t[i]))
    }
  }

  /** What the forests of one part make of every cell. */
  private factors(w: Window, k: number, features: ((i: number) => number)[], use: string, only?: ArrayLike<number>) {
    const part = w.parts[k]
    const n = this.cells.n
    // Sets grown on the same rows share their bins.
    const bins = new Map<string, Uint8Array>()
    const rows = part.sets.map(({ columns, edges, bins: name }) => {
      if (bins.has(name)) return bins.get(name)!
      const out = new Uint8Array(n * columns.length)
      columns.forEach((column, c) => {
        const [read, list] = [features[column], edges[c]]
        for (let i = 0; i < n; i++) {
          const x = read(i)
          let low = 0,
            high = list.length
          while (low < high) {
            const mid = (low + high) >> 1
            if (list[mid] < x) low = mid + 1
            else high = mid
          }
          out[i * columns.length + c] = low
        }
      })
      bins.set(name, out)
      return out
    })
    const held = w.held.get(use + k)
    const changed = (i: number) =>
      !held ||
      rows.some((b, s) => {
        const wide = part.sets[s].columns.length
        for (let c = i * wide; c < (i + 1) * wide; c++) if (b[c] !== held.bins[s][c]) return true
        return false
      })
    const chosen = only ? Uint32Array.from(only) : Uint32Array.from(this.cells.lat.keys()).filter(changed)
    const each = part.sets.map((set, s) => logs(set, rows[s], chosen))
    const up = held && !only ? held.up : new Float32Array(n).fill(1)
    chosen.forEach((cell, i) => {
      if (part.averaged === 'logs') up[cell] = Math.exp(each.reduce((a, l) => a + l[i], 0) / each.length)
      else up[cell] = each.reduce((a, l) => a + Math.exp(l[i]), 0) / each.length
    })
    if (!only) w.held.set(use + k, { bins: rows, up })
    return up
  }
}
