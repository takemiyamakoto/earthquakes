// A recent epicenter suggests a normal displacement for each compatible
// historical patch. Compute the response at every cell sharing such a patch.
import { dot, R, rad, xyz, type XYZ } from './catalog.ts'
import type { Cells } from './outlook.ts'
import { ecef, geodetic, height } from './patches.ts'
import type { Component, Fit } from './subsurface.ts'

interface Edge {
  i: number
  j: number
  root: number
  J: number[]
}

interface Response {
  affinity: number
  bend: number
}

const nodes = [0, Math.sqrt(3), -Math.sqrt(3)]
// Common denominator 6 cancels on renormalizing each supported patch.
const weight = (x: number) => (x === 0 ? 4 : 1)

// The WGS84 radii of curvature convert normal motion at depth to motion
// on the unit sphere used by Cells.near. East and north stay local even
// at the date line. Lengths, including the catalogue depth, are in km.
function tangent(normal: XYZ, lat: number, lon: number, depth: number) {
  const eccentricitySquared = 6.69437999014e-3
  const q = 1 - eccentricitySquared * Math.sin(lat * rad) ** 2
  const prime = 6378.137 / Math.sqrt(q)
  const meridian = (prime * (1 - eccentricitySquared)) / q
  const east = (R * dot(normal, xyz(0, lon + 90))) / (prime - depth)
  const north = (R * dot(normal, xyz(lat + 90, lon))) / (meridian - depth)
  return { east, north }
}

function integrate(cells: Cells, p: Component) {
  // Each row stores unnormalized mass, two depth moments and six derivatives.
  const rows = new Map<number, Float64Array>()
  const [a, b, normal] = p.axes
  const origin = ecef(p.origin)
  const width = Math.max(40, 0.48 * cells.km)
  const unit = Math.min(25, p.sigma, ...p.spread)
  const samples: number[] = []
  let retained = 0
  for (const x of nodes)
    for (const y of nodes) {
      const u = x * p.spread[0],
        v = y * p.spread[1]
      const phi = [1, x, y, (x * x - 1) / Math.SQRT2, x * y, (y * y - 1) / Math.SQRT2]
      for (const z of nodes) {
        const h = height(p, u, v) + p.sigma * z
        const at = (k: number) => origin[k] + u * a[k] + v * b[k] + h * normal[k]
        const [lat, lon, depth] = geodetic([at(0), at(1), at(2)])
        if (depth < 0 || depth > 700) continue
        const { east, north } = tangent(normal, lat, lon, depth)
        samples.length = 0
        let mass = 0,
          gradient = 0
        cells.near(lat, lon, 3.5 * width, (i, dx, dy, r) => {
          const w = Math.exp(-0.5 * (r / width) ** 2)
          const d = (unit * (dx * east + dy * north)) / (width * width)
          samples.push(i, w, d)
          mass += w
          gradient += w * d
        })
        if (!mass) continue
        const node = weight(x) * weight(y) * weight(z)
        retained += node
        for (let k = 0; k < samples.length; k += 3) {
          const i = samples[k]
          const w = (node * samples[k + 1]) / mass
          // Subtract the derivative of this node's spatial normalizer.
          const d = w * (samples[k + 2] - gradient / mass)
          let row = rows.get(i)
          if (!row) rows.set(i, (row = new Float64Array(9)))
          row[0] += w
          row[1] += w * depth
          row[2] += w * depth * depth
          for (let m = 0; m < 6; m++) row[3 + m] += d * phi[m]
        }
      }
    }
  return { rows, retained }
}

export function projection(cells: Cells, fit: Fit) {
  if (!Number.isInteger(fit.fit.years[1]) || fit.fit.years[1] > 2023)
    throw Error('Expected a historical fit through 2023 or earlier')
  const sources: Edge[][] = Array.from({ length: cells.n }, () => [])
  const destinations: Edge[][] = fit.patches.map(() => [])
  const mass = new Float64Array(cells.n),
    first = mass.slice(),
    second = mass.slice()
  for (const [j, p] of fit.patches.entries()) {
    if (!p.weight) continue
    const { rows, retained } = integrate(cells, p)
    if (!retained) continue
    const scale = p.weight / retained
    for (const [i, row] of rows) {
      const w = row[0] * scale
      mass[i] += w
      first[i] += row[1] * scale
      second[i] += row[2] * scale
      const J = Array.from({ length: 6 }, (_, m) => row[m + 3] / row[0])
      const edge = { i, j, root: Math.sqrt(w), J }
      sources[i].push(edge)
      destinations[j].push(edge)
    }
  }
  for (let i = 0; i < cells.n; i++) {
    const scale = Math.sqrt(mass[i] + 1 / cells.n)
    for (const edge of sources[i]) edge.root /= scale
  }

  function source(i: number) {
    if (!sources[i]) throw RangeError('Invalid source cell')
    const depth = mass[i] ? first[i] / mass[i] : 0
    const scatter = mass[i] ? Math.sqrt(Math.max(0, second[i] / mass[i] - depth * depth)) : 0
    const response = new Map<number, Response>()
    const steps: { j: number; theta: number[] }[] = []
    let support = 0
    for (const { j, root, J } of sources[i]) {
      support += root * root
      let square = 0.04
      for (const x of J) square += x * x
      const scale = (0.6 * root) / Math.sqrt(square)
      const theta = J.map((x) => x * scale)
      steps.push({ j, theta })
      for (const dest of destinations[j]) {
        const w = root * dest.root
        let change = 0
        for (let m = 0; m < 6; m++) change += dest.J[m] * theta[m]
        const pair = response.get(dest.i)
        if (pair) {
          pair.affinity += w
          pair.bend += w * change
        } else response.set(dest.i, { affinity: w, bend: w * change })
      }
    }
    return { support, depth, scatter, cells: response, steps }
  }
  return { source }
}
