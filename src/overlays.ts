// Optional map layers from independent data: stations, Slab2 and catalog
// quality. Each file loads the first time its switch is turned on.
import { clamp, count, xyz, type Quake, type XYZ } from './catalog.ts'
import { ramp } from './curvature-map.ts'

export interface Pen {
  ctx: CanvasRenderingContext2D
  X: (p: XYZ) => number
  Y: (p: XYZ) => number
  front: (p: XYZ) => boolean
  path: (points: XYZ[]) => boolean
  r: number
}
export type Overlay = (pen: Pen) => void
export const get = async <T>(file: string): Promise<T> => {
  const r = await fetch('./data/' + file)
  if (!r.ok) throw new Error(file + ' ' + r.status)
  return r.json()
}
const once = <T>(make: () => Promise<T>) => {
  let held: Promise<T> | undefined
  return () => (held ??= make())
}

export const stations = once(async (): Promise<Overlay> => {
  const { sites } = await get<{ sites: [number, number, number, number][] }>('stations.json')
  const points = sites.filter((s) => s[3] >= 2015).map(([a, b]) => xyz(a, b))
  return ({ ctx, X, Y, front, r }) => {
    ctx.fillStyle = '#dff4ffb0'
    const s = clamp(r / 260, 1, 3.4)
    ctx.beginPath()
    for (const p of points) {
      if (!front(p)) continue
      const [x, y] = [X(p), Y(p)]
      ctx.moveTo(x, y - s)
      ctx.lineTo(x + s, y + s * 0.75)
      ctx.lineTo(x - s, y + s * 0.75)
    }
    ctx.fill()
  }
})

/** Line segments where a lattice of depths crosses one value. */
export function contour(node: Map<string, number>, value: number) {
  const out: [number, number][][] = []
  for (const [key, a] of node) {
    const [i, j] = key.split(',').map(Number)
    const b = node.get(i + ',' + (j + 1)),
      c = node.get(i + 1 + ',' + (j + 1)),
      d = node.get(i + 1 + ',' + j)
    if (b === undefined || c === undefined || d === undefined) continue
    const corner: [number, number, number][] = [[i, j, a], [i, j + 1, b], [i + 1, j + 1, c], [i + 1, j, d]]
    const cut: [number, number][] = []
    corner.forEach((p, k) => {
      const q = corner[(k + 1) % 4]
      if (p[2] < value === q[2] < value) return
      const t = (value - p[2]) / (q[2] - p[2])
      cut.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])])
    })
    for (let k = 0; k + 1 < cut.length; k += 2) out.push([cut[k], cut[k + 1]])
  }
  return out
}
export const slabContours = once(async (): Promise<Overlay> => {
  const { slabs, step } = await get<{ step: number; slabs: Record<string, number[][]> }>('slab2.json')
  const levels = [50, 100, 200, 300, 400, 500, 600]
  const lines = levels.map(() => [] as [XYZ, XYZ][])
  for (const runs of Object.values(slabs)) {
    const node = new Map<string, number>()
    for (const [i, j, ...z] of runs) z.forEach((d, k) => node.set(i + ',' + (j + k), d / 10))
    levels.forEach((z, k) => {
      for (const [a, b] of contour(node, z)) lines[k].push([xyz(a[0] * step, a[1] * step), xyz(b[0] * step, b[1] * step)])
    })
  }
  return ({ ctx, X, Y, front, r }) => {
    ctx.lineWidth = clamp(r / 420, 0.8, 1.8)
    lines.forEach((set, k) => {
      ctx.beginPath()
      for (const [a, b] of set) {
        if (!front(a) || !front(b)) continue
        ctx.moveTo(X(a), Y(a))
        ctx.lineTo(X(b), Y(b))
      }
      ctx.strokeStyle = `rgba(120,225,240,${0.95 - 0.1 * k})`
      ctx.stroke()
    })
  }
})

interface Cell {
  lat: number
  lon: number
  width: number
  station_km: number
  n: number
  pinned: number | null
  depth_error: number | null
  completeness: number | null
}
/** Depths the catalog assigns by convention when it cannot resolve them. */
export const pinned = (z: number) => z === 5 || z === 10 || z === 33 || z === 35 || (z >= 100 && z % 50 === 0)
export type Fill = 'density' | 'pinned' | 'depth_error' | 'completeness' | 'station_km'
export const fills: Record<Fill, { low: number; high: number; ends: [string, string]; about: string }> = {
  density: { low: 0, high: 1, ends: ['1', ''], about: 'Selected earthquakes per cell, on a log scale.' },
  pinned: { low: 0, high: 1, ends: ['0%', '100%'], about: 'Share of events with a depth assigned by convention.' },
  depth_error: { low: 2, high: 12, ends: ['≤ 2 km', '12+ km'], about: 'Median reported error where depth was solved.' },
  completeness: { low: 4, high: 5, ends: ['M4.0', 'M5.0'], about: 'Magnitude above which nearly all events appear, M4+ 2015–25.' },
  station_km: { low: 0, high: 2000, ends: ['0 km', '2,000+ km'], about: 'Distance to the fourth-nearest station on record in July 2020.' },
}
const observation = once(() => get<{ step: number; cells: Cell[] }>('observation.json'))

/** Colored cells, blank where fewer than ten events support a value. */
export async function fill(kind: Fill, events: Quake[]): Promise<{ overlay: Overlay; top: string }> {
  const { step, cells } = await observation()
  let top = ''
  let value: (c: Cell, i: number) => number | null = (c) => c[kind as Exclude<Fill, 'density'>]
  if (kind === 'density') {
    const rows = Math.round(180 / step),
      start: number[] = []
    cells.forEach((c, i) => (start[Math.floor((c.lat + 90) / step)] ??= i))
    const n = new Uint32Array(cells.length)
    for (const e of events) {
      const row = Math.min(rows - 1, Math.floor((e.lat + 90) / step))
      const size = Math.round(360 / cells[start[row]].width)
      n[start[row] + (Math.floor(((((e.lon + 180) % 360) + 360) % 360) / (360 / size)) % size)]++
    }
    const most = n.reduce((a, b) => Math.max(a, b), 1)
    top = count(most)
    value = (_, i) => (n[i] ? Math.log(n[i]) / Math.max(1, Math.log(most)) : null)
  }
  const { low, high } = fills[kind]
  const shapes = cells.flatMap((c, i) => {
    const v = value(c, i)
    if (v === null) return []
    const [a, b] = [c.lat - step / 2, c.lat + step / 2]
    const [w, e] = [c.lon - c.width / 2, c.lon + c.width / 2]
    const n = Math.max(1, Math.ceil(c.width / 5))
    const edge = Array.from({ length: n + 1 }, (_, k) => w + ((e - w) * k) / n)
    const ring = [...edge.map((l) => xyz(a, l)), ...edge.reverse().map((l) => xyz(b, l))]
    return [{ ring, color: `rgba(${ramp[Math.round(255 * clamp((v - low) / (high - low), 0, 1))].join(',')},.5)` }]
  })
  return {
    top,
    overlay: ({ ctx, X, Y, front }) => {
      for (const { ring, color } of shapes) {
        if (!ring.every(front)) continue
        ctx.beginPath()
        for (const p of ring) ctx.lineTo(X(p), Y(p))
        ctx.closePath()
        ctx.fillStyle = color
        ctx.fill()
      }
    },
  }
}
