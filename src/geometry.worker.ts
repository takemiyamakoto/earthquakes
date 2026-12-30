import { cloud, geometry, radius, type Fit } from './subsurface.ts'
import { densityGrid } from './density.ts'
import { isoSurface } from './isosurface.ts'
import { voxels } from './voxels.ts'

let fit: Fit
let grid: ReturnType<typeof densityGrid> | undefined
let key = ''
/** Without a level, send the sampled volume itself for the GPU to draw. */
export type Request = { fit: Fit } | { lat: number; lon: number; level?: number; id: number }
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
  if (level === undefined) {
    const volume = voxels(values, nx, ny, nz)
    self.postMessage({ volume, id }, { transfer: [volume.field.buffer, volume.haze.buffer, volume.blocks.buffer] })
    return
  }
  const { positions, triangles } = isoSurface(values, nx, ny, nz, level)
  // Skip the corners of the sampling grid. The renderer blends back into
  // the global field before the edge of the sampled area.
  const half = (nx - 1) / 2
  const sampled = (i: number) => (positions[3 * i] - half) ** 2 + (positions[3 * i + 1] - half) ** 2 <= half ** 2
  let count = 0
  for (let i = 0; i < triangles.length; i += 3) {
    if (!sampled(triangles[i]) && !sampled(triangles[i + 1]) && !sampled(triangles[i + 2])) continue
    triangles[count++] = triangles[i]
    triangles[count++] = triangles[i + 1]
    triangles[count++] = triangles[i + 2]
  }
  const surface = geometry(positions, triangles.subarray(0, count), position)
  self.postMessage({ surface, id }, { transfer: [surface.points.buffer, surface.depth.buffer, surface.normal.buffer, triangles.buffer] })
}
