// The three bits of a corner number are its x, y and z offsets. For each
// possible set of corners above the level, list the edges that cross it.
const edges = Array.from({ length: 256 }, (_, mask) => {
  const list: [number, number][] = []
  for (let a = 0; a < 7; a++) {
    for (const axis of [1, 2, 4]) {
      const b = a | axis
      if (((mask >> a) ^ (mask >> b)) & 1) list.push([a, b])
    }
  }
  return list
})

/** Surface nets for values[x + nx * (y + ny * z)]. Positions are in grid
 * coordinates. Faces point from high values to low. A nonfinite sample
 * removes its incident cells, leaving a hole in the surface. */
export function isoSurface(values: Float32Array, nx: number, ny: number, nz: number, level: number) {
  if (![nx, ny, nz].every((n) => Number.isInteger(n) && n >= 2) || nx * ny * nz !== values.length)
    throw new RangeError('Expected a 3D grid with at least two samples along each axis')
  if (!Number.isFinite(level)) throw new RangeError('Expected a finite surface level')

  const positions: number[] = []
  const triangles: number[] = []
  const row = nx + 1,
    slice = row * (ny + 1)
  // Four cells share a crossed edge. Only this slice and the previous one
  // can contribute a vertex to a face we're about to emit.
  const ids = new Int32Array(2 * slice)
  function distance2(a: number, b: number) {
    const x = positions[3 * a] - positions[3 * b]
    const y = positions[3 * a + 1] - positions[3 * b + 1]
    const z = positions[3 * a + 2] - positions[3 * b + 2]
    return x * x + y * y + z * z
  }
  function quad(i: number, u: number, v: number, positive: boolean) {
    const a = ids[i],
      c = ids[i - u - v]
    const b = ids[i - (positive ? u : v)],
      d = ids[i - (positive ? v : u)]
    if (b < 0 || c < 0 || d < 0) return
    // Prefer the shorter diagonal where a face bends.
    if (distance2(a, c) <= distance2(b, d)) triangles.push(a, b, c, a, c, d)
    else triangles.push(a, b, d, b, c, d)
  }

  const s = new Float32Array(8)
  for (let k = 0; k <= nz; k++) {
    const z = Math.max(0, k - 1),
      dz = Math.min(k, nz - 1) - z
    const back = k % 2 ? slice : -slice
    for (let j = 0; j <= ny; j++) {
      const y = Math.max(0, j - 1),
        dy = Math.min(j, ny - 1) - y
      const base = (z * ny + y) * nx
      const start = (k % 2) * slice + j * row
      const north = dy * nx,
        up = dz * nx * ny
      let left = 0
      // The outermost cells collapse onto grid faces and edges. This puts
      // the rim exactly on the data boundary without extrapolation or a cap.
      for (let i = 0; i <= nx; i++) {
        const index = start + i
        ids[index] = -1
        // Reuse the previous cell's right face. In uniform regions we need
        // only four comparisons and don't touch the interpolation buffer.
        const p = base + Math.min(i, nx - 1),
          q = p + up
        const right =
          (values[p] > level ? 1 : 0) |
          (values[p + north] > level ? 4 : 0) |
          (values[q] > level ? 16 : 0) |
          (values[q + north] > level ? 64 : 0)
        const mask = (i ? left : right) | (right << 1)
        left = right
        if (!mask || mask === 255) continue
        const x = Math.max(0, i - 1),
          dx = Math.min(i, nx - 1) - x
        s[0] = values[p - dx]
        s[1] = values[p]
        s[2] = values[p + north - dx]
        s[3] = values[p + north]
        s[4] = values[q - dx]
        s[5] = values[q]
        s[6] = values[q + north - dx]
        s[7] = values[q + north]
        if (!Number.isFinite(s[0] + s[1] + s[2] + s[3] + s[4] + s[5] + s[6] + s[7])) continue

        // One shared vertex per crossing cell, at the mean of the linearly
        // interpolated crossings. No smoothing across missing samples.
        let a = 0,
          b = 0,
          c = 0
        const cuts = edges[mask]
        for (const [lo, hi] of cuts) {
          const t = (level - s[lo]) / (s[hi] - s[lo])
          const axis = lo ^ hi
          a += axis === 1 ? t : lo & 1
          b += axis === 2 ? t : (lo >> 1) & 1
          c += axis === 4 ? t : (lo >> 2) & 1
        }
        ids[index] = positions.length / 3
        positions.push(x + (dx * a) / cuts.length, y + (dy * b) / cuts.length, z + (dz * c) / cuts.length)

        // Only the three edges out of corner 0 are owned by this cell.
        // Cyclic orders yz, zx, xy give positive x, y, z normals.
        const high = Boolean(mask & 1)
        if (j && k && high !== Boolean(mask & 2)) quad(index, row, back, high)
        if (k && i && high !== Boolean(mask & 4)) quad(index, back, 1, high)
        if (i && j && high !== Boolean(mask & 16)) quad(index, 1, row, high)
      }
    }
  }
  return { positions: new Float32Array(positions), triangles: new Uint32Array(triangles) }
}
