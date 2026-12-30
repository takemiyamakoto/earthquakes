// A local quadratic approximation to log score and coverage at a
// fixed area. For the latter the cutoff moves with competing cells.
import assert from 'node:assert/strict'
import { writeFileSync, readFileSync } from 'node:fs'
import { anchor, dir } from './warp-prefix.mjs'
import { design } from './warp-design.mjs'
import { windowWeight } from '../src/warp-maps.ts'
import { width as d } from '../src/warp-field.ts'

const vec = (n = d) => new Float64Array(n)
export const stats = () => ({ g: vec(), h: vec(d * d), rg: vec(), rh: vec(d * d), n: 0 })
export function accumulate(out, { q, cut, obs }, columns, tail) {
  const { g, h, rg, rh } = out
  const x = vec(),
    mean = vec(),
    edge = vec(),
    a = vec()
  let area = 0,
    expected = 0,
    actual = 0
  const n = obs.length
  // Gaussian derivative of a smoothed hit indicator, in natural log units.
  const derivative = (z) => Math.exp(-0.5 * (z / 0.45) ** 2)
  for (let i = 0; i < q.length; i++) {
    if (!q[i]) continue
    const z = Math.log(q[i] / cut),
      factor = windowWeight(z, tail),
      w = derivative(z)
    area += w
    expected += w * q[i]
    if (!factor) continue
    for (let j = 0; j < d; j++) {
      const v = (x[j] = columns[j][i] * factor)
      if (!v) continue
      const u = q[i] * v
      mean[j] += u
      edge[j] += w * u
      a[j] += w * v
      for (let k = 0; k <= j; k++) {
        const f = n * u * x[k]
        h[j * d + k] += f
        rh[j * d + k] += w * f
      }
    }
  }
  assert(area > 0)
  for (const i of obs) {
    assert(q[i] > 0)
    const z = Math.log(q[i] / cut),
      factor = windowWeight(z, tail),
      w = derivative(z)
    actual += w
    for (let j = 0; j < d; j++) {
      const v = columns[j][i] * factor
      g[j] += v
      rg[j] += w * v
    }
  }
  for (let j = 0; j < d; j++) a[j] /= area
  for (let j = 0; j < d; j++) {
    g[j] -= n * mean[j]
    rg[j] -= n * edge[j] + a[j] * (actual - n * expected)
    for (let k = 0; k <= j; k++) {
      h[j * d + k] -= n * mean[j] * mean[k]
      rh[j * d + k] += n * (a[j] * a[k] * expected - a[k] * edge[j] - a[j] * edge[k])
    }
  }
  out.n += n
}
const file = (key, y) => dir + 'moments-' + key + y + '.json'
export const moments = (key, y) => JSON.parse(readFileSync(file(key, y)))
if (import.meta.main) {
  const key = process.argv[2],
    y = Number(process.argv[3])
  assert(key === 'models' || (key === 'early' && y <= 2020))
  const field = design(y)
  const { days } = anchor(key, y)
  const result = [0, 0.25].map((tail) => {
    const m = stats()
    for (const row of days) accumulate(m, row, field(row.t), tail)
    return { tail, n: m.n, g: [...m.g], h: [...m.h], rg: [...m.rg], rh: [...m.rh] }
  })
  writeFileSync(file(key, y), JSON.stringify(result))
  console.log(key, y, result[0].n)
}
