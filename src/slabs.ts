import { R, xyz, type XYZ } from './catalog.ts'

/** Packed USGS Slab2 grids from scripts/web.py. Runs are [row, first column, ...depths]. */
export interface SlabData {
  step: number
  unit_km: number
  slabs: Record<string, number[][]>
}
export interface SlabVertex {
  /** Earth-centered position in Earth radii, with positive depths inward. */
  point: XYZ
  depth: number
  slab: string
}
export interface SlabMesh {
  vertices: SlabVertex[]
  /** Triples of vertex indices, counterclockwise from outside Earth. */
  triangles: Uint32Array
  /** Segments on the same triangles, in Earth radii, with their depth in km. */
  contours: [XYZ, XYZ, number][]
}

const levels = [50, 100, 200, 300, 400, 500, 600]

/** Interpolate on the short edge even where it crosses 180°. Keep each
 * contour at its stated radius instead of letting the chord sag inward. */
function cut(a: SlabVertex, b: SlabVertex, depth: number): XYZ {
  if (a.depth === depth) return a.point
  if (b.depth === depth) return b.point
  const t = (depth - a.depth) / (b.depth - a.depth)
  const p = a.point.map((v, i) => v + (b.point[i] - v) * t)
  const k = (1 - depth / R) / Math.hypot(...p)
  return [k * p[0], k * p[1], k * p[2]]
}

/** Mesh each slab separately. A coarse display cell needs every original
 * sample in the block, including its interior. Never span a gap in the grid. */
export function slabMesh(data: SlabData, stride = 1): SlabMesh {
  const width = Math.round(360 / data.step)
  if (!(Number.isInteger(stride) && stride > 0 && width % stride === 0))
    throw new RangeError('Slab stride must divide the number of longitude columns')
  const vertices: SlabVertex[] = []
  const triangles: number[] = []
  const contours: SlabMesh['contours'] = []
  function face(i: number, j: number, k: number) {
    triangles.push(i, j, k)
    let a = vertices[i],
      b = vertices[j],
      c = vertices[k]
    // Order shallow to deep. A crossing always cuts the long depth interval
    // a–c and exactly one of a–b or b–c. Flat triangles have no crossing.
    if (a.depth > b.depth) [a, b] = [b, a]
    if (b.depth > c.depth) [b, c] = [c, b]
    if (a.depth > b.depth) [a, b] = [b, a]
    for (const depth of levels) {
      if (depth > c.depth) break
      if (depth <= a.depth) continue
      const p = cut(a, c, depth)
      const q = depth <= b.depth ? cut(a, b, depth) : cut(b, c, depth)
      if (p !== q) contours.push([p, q, depth])
    }
  }
  // Longitude wraps within a row. Latitude never wraps.
  const key = (i: number, j: number) => i * width + (((j % width) + width) % width)
  for (const [slab, runs] of Object.entries(data.slabs)) {
    const samples = new Map<number, number[]>()
    for (const run of runs) {
      for (let n = 2; n < run.length; n++) {
        const id = key(run[0], run[1] + n - 2)
        const z = samples.get(id)
        if (z) z.push(run[n])
        else samples.set(id, [run[n]])
      }
    }
    const indices = new Map<number, number>()
    function vertex(i: number, j: number) {
      const id = key(i, j)
      const found = indices.get(id)
      if (found !== undefined) return found
      // Some 0.02° source grids contributed several samples to a 0.2°
      // display node. Use the median within this slab and this node only.
      const z = samples.get(id)!
      if (z.length > 1) z.sort((a, b) => a - b)
      const depth = (z[(z.length - 1) >> 1] + z[z.length >> 1]) * 0.5 * data.unit_km
      const point = xyz(i * data.step, j * data.step).map((x) => x * (1 - depth / R)) as XYZ
      const index = vertices.push({ point, depth, slab }) - 1
      indices.set(id, index)
      return index
    }
    cell: for (const id of samples.keys()) {
      const i = Math.floor(id / width),
        j = id - i * width
      if (i % stride || j % stride) continue
      for (let r = i; r <= i + stride; r++)
        for (let c = j; c <= j + stride; c++) if (!samples.has(key(r, c))) continue cell
      const a = vertex(i, j),
        b = vertex(i, j + stride)
      const c = vertex(i + stride, j + stride),
        d = vertex(i + stride, j)
      // Split along the smaller depth step to avoid an artificial steep seam.
      if (Math.abs(vertices[a].depth - vertices[c].depth) <= Math.abs(vertices[b].depth - vertices[d].depth)) {
        face(a, b, c)
        face(a, c, d)
      } else {
        face(a, b, d)
        face(b, c, d)
      }
    }
  }
  return { vertices, triangles: Uint32Array.from(triangles), contours }
}
