import { cloud, geometry, radius, type Fit } from './subsurface.ts'
import { densityGrid } from './density.ts'
import { isoSurface } from './isosurface.ts'

let fit: Fit
let grid: ReturnType<typeof densityGrid> | undefined
let key = ''
export type Request = { fit: Fit } | { lat: number; lon: number; level: number; id: number }
self.onmessage = ({ data }: MessageEvent<Request>) => {
  if ('fit' in data) {
    fit = data.fit
    const points = cloud(fit.patches)
    self.postMessage({ cloud: points }, { transfer: [points.buffer] })
    return
  }
  const { lat, lon, level, id } = data
  if (!grid || key !== lat + '/' + lon) {
    grid = densityGrid(fit.patches, fit.fit.events, lat, lon, radius, 10)
    key = lat + '/' + lon
  }
  const { values, nx, ny, nz, position } = grid
  const { positions, triangles } = isoSurface(values, nx, ny, nz, level)
  // The sampling square includes four corners outside the circular cut.
  // Only keep faces with a visible vertex. Pixels crossing the rim get
  // clipped to the exact circle by the renderer.
  const half = (nx - 1) / 2
  const inCut = (i: number) => (positions[3 * i] - half) ** 2 + (positions[3 * i + 1] - half) ** 2 <= half ** 2
  let count = 0
  for (let i = 0; i < triangles.length; i += 3) {
    if (!inCut(triangles[i]) && !inCut(triangles[i + 1]) && !inCut(triangles[i + 2])) continue
    triangles[count++] = triangles[i]
    triangles[count++] = triangles[i + 1]
    triangles[count++] = triangles[i + 2]
  }
  const surface = geometry(positions, triangles.subarray(0, count), position)
  self.postMessage({ surface, id }, { transfer: [surface.points.buffer, surface.normal.buffer, triangles.buffer] })
}
