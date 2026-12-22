export type XYZ = [number, number, number]
export type Pair = [number, number]
// z(x,y) in km, on the basis 1, east, north, east², east·north, north².
export type Coefficients = [number, number, number, number, number, number]
export interface Sheet {
  coef: Coefficients
  n: number
  center: Pair
  spread: XYZ
}
export interface Scores {
  n: number
  plane: number
  curve: number
  median: number
}
export interface Feature {
  center: Pair
  spread: XYZ
  train: number
  at_ten: number
  plane: { weights: Pair; bias: number; divisor: number }
  surface: { pooled: Coefficients; sheets: Sheet[] }
  without_ten: Feature['plane'] | null
  curve_without_ten: Coefficients | null
  test: Scores
  children: Feature[]
  point: XYZ
  id: number
}
export interface Model {
  train: number
  test: number
  test_start: string
  catalog: string
  global_mae: number
  nodes: Feature[]
  levels: {
    count: number
    test: Scores
    sensitivity: {
      n: number
      refit: number
      original: number
      curve_refit: number
      curve_original: number
    }
  }[]
}
export interface Quake {
  id: string
  time: string
  place: string
  lat: number
  lon: number
  depth: number
  mag: number
  month: number
  point: XYZ
  branch: Feature[]
}
export const firstYear = 2015
export const months = 11 * 12
export const rad = Math.PI / 180
export const R = 6371
export function xyz(lat: number, lon: number): XYZ {
  const c = Math.cos(lat * rad)
  return [c * Math.cos(lon * rad), c * Math.sin(lon * rad), Math.sin(lat * rad)]
}
export function dot(a: XYZ, b: XYZ) {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
export const clamp = (x: number, min: number, max: number) => Math.max(min, Math.min(max, x))
export const wrap = (x: number) => x - Math.floor((x + 180) / 360) * 360

export function prepare(nodes: Feature[]) {
  const levels: Feature[][] = []
  function visit(group: Feature[], level: number) {
    const list = (levels[level] ??= [])
    for (const feature of group) {
      feature.id = list.push(feature)
      feature.point = xyz(...feature.center)
      if (feature.children.length) visit(feature.children, level + 1)
    }
  }
  visit(nodes, 0)
  return levels
}
export function route(point: XYZ, nodes: Feature[]) {
  const branch: Feature[] = []
  while (nodes.length) {
    const best = nodes.reduce((a, b) => (dot(a.point, point) >= dot(b.point, point) ? a : b))
    branch.push(best)
    nodes = best.children
  }
  return branch
}

// Canonical catalog has six unquoted scalar fields, then one CSV place
// (possibly quoted with commas/doubled quotes). Newlines in place are forbidden.
export function parseCatalog(csv: string, nodes: Feature[]): Quake[] {
  return csv
    .trimEnd()
    .split('\n')
    .slice(1)
    .map((row) => {
      const [id, time, lat, lon, depth, mag, ...rest] = row.split(',')
      const place = rest.join(',')
      const point = xyz(+lat, +lon)
      return {
        id,
        time,
        lat: +lat,
        lon: +lon,
        depth: +depth,
        mag: +mag,
        point,
        place: place.startsWith('"') ? place.slice(1, -1).replaceAll('""', '"') : place,
        month: (+time.slice(0, 4) - firstYear) * 12 + +time.slice(5, 7) - 1,
        branch: route(point, nodes),
      }
    })
}

export function frame(f: Feature) {
  const [a, b] = f.center
  const east = xyz(0, b + 90)
  const north = xyz(a + 90, b)
  function project(p: XYZ): Pair {
    const x = dot(p, east),
      y = dot(p, north)
    const r = Math.hypot(x, y)
    const k = r < 1e-14 ? 0 : (R * Math.atan2(r, dot(p, f.point))) / r
    return [x * k, y * k]
  }
  function unproject(x: number, y: number): XYZ {
    const d = Math.hypot(x, y)
    if (!d) return f.point
    return f.point.map(
      (v, i) => v * Math.cos(d / R) + ((east[i] * x + north[i] * y) * Math.sin(d / R)) / d,
    ) as XYZ
  }
  return { project, unproject }
}

export function predict(f: Feature, x: number, y: number) {
  const {
    bias,
    weights: [e, n],
    divisor,
  } = f.plane
  const round = (v: number) => Math.sign(v) * Math.round(Math.abs(v))
  return clamp(Math.trunc((bias + e * round(x) + n * round(y)) / divisor), 0, 7000) / 10
}
export function slope(f: Feature) {
  const [e, n] = f.plane.weights
  const angle = Math.atan2(n, e)
  const dip = Math.atan(Math.hypot(e, n) / (10 * f.plane.divisor)) / rad
  return { angle, dip, bearing: (450 - angle / rad) % 360 }
}

export const colors = ['#ffba52', '#ff6643', '#ef559f', '#a884ff']
export const band = (depth: number) => (depth < 35 ? 0 : depth < 70 ? 1 : depth < 300 ? 2 : 3)
export const levelNames = ['Broad', 'Regional', 'Local']
export function formatCoordinate(lat: number, lon: number) {
  return (
    Math.abs(lat).toFixed(2) +
    '°' +
    (lat >= 0 ? 'N' : 'S') +
    '  ' +
    Math.abs(lon).toFixed(2) +
    '°' +
    (lon >= 0 ? 'E' : 'W')
  )
}
export function count(n: number) {
  return n.toLocaleString('en-US')
}
