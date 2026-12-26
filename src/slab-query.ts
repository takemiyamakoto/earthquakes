import { dot, R, xyz } from './catalog.ts'
import type { SlabMesh } from './slabs.ts'

// Region titles from the USGS Slab2 ScienceBase index (doi:10.5066/F7PV6JNV).
const regions: Record<string, string> = {
  alu: 'Alaska',
  cal: 'Calabria',
  cam: 'Central America',
  car: 'Caribbean',
  cas: 'Cascadia',
  cot: 'Cotabato',
  hal: 'Halmahera',
  hel: 'Hellenic Arc',
  him: 'Himalaya',
  hin: 'Hindu Kush',
  izu: 'Izu–Bonin',
  ker: 'Kermadec',
  kur: 'Kamchatka–Kuril Islands–Japan',
  mak: 'Makran',
  man: 'Manila Trench',
  mue: 'Muertos Trough',
  pam: 'Pamir',
  phi: 'Philippines',
  png: 'New Guinea',
  puy: 'Puysegur',
  ryu: 'Ryukyu',
  sam: 'South America',
  sco: 'Scotia Sea',
  sol: 'Solomon Islands',
  sul: 'Sulawesi',
  sum: 'Sumatra–Java',
  van: 'Vanuatu',
}
export const slabName = (code: string) => (Object.hasOwn(regions, code) ? regions[code] : code)

/** Depths in km where the radial line under this epicenter meets the mesh.
 * Keep every overlap. Selecting by observed depth would bias the comparison. */
export function slabDepths({ vertices, triangles }: SlabMesh, lat: number, lon: number) {
  const east = xyz(0, lon + 90),
    north = xyz(lat + 90, lon),
    up = xyz(lat, lon)
  const hits: { slab: string; depth: number }[] = []
  for (let i = 0; i < triangles.length; i += 3) {
    const { point: a, slab } = vertices[triangles[i]]
    const b = vertices[triangles[i + 1]].point,
      c = vertices[triangles[i + 2]].point
    // Project onto a plane perpendicular to the ray, even at the date line.
    const ax = dot(a, east),
      bx = dot(b, east),
      cx = dot(c, east)
    if (Math.min(ax, bx, cx) > 1e-12 || Math.max(ax, bx, cx) < -1e-12) continue
    const ay = dot(a, north),
      by = dot(b, north),
      cy = dot(c, north)
    // Signed subtriangle areas give the barycentric weights of the origin.
    const u = bx * cy - by * cx,
      v = cx * ay - cy * ax,
      w = ax * by - ay * bx
    const area = u + v + w
    if (!area || Math.min(u / area, v / area, w / area) < -1e-10) continue
    const radius = (u * dot(a, up) + v * dot(b, up) + w * dot(c, up)) / area
    if (radius <= 0) continue // Antipode.
    const depth = R * (1 - radius)
    // On a shared edge several triangles describe the same intersection.
    if (!hits.some((h) => h.slab === slab && Math.abs(h.depth - depth) < 1e-6)) hits.push({ slab, depth })
  }
  return hits.sort((a, b) => a.depth - b.depth)
}
