// Fit on earlier windows only. Conditional likelihood over the eligible
// cells, with the same reference tilt in observations and normalizers.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { writeFileSync } from 'node:fs'
import { years } from './response-prepare.mjs'
import { training } from './support-sample.mjs'
import { folder } from './support-prior.mjs'
import { compress } from './train-novel.mjs'
import { bound } from './train-clean.mjs'
import { width } from '../src/support.ts'

const vec = (n) => new Float64Array(n)
function step(blocks, b, tilt, fixed) {
  const d = fixed ? 20 : width
  const h = vec(d * d),
    g = vec(d),
    mu = vec(d),
    q = vec(512)
  let total = 0
  for (const { days, x, edge, w } of blocks) {
    for (let a = 0; a < days.length; a++) {
      const [start, n] = days[a],
        split = start + n,
        end = days[a + 1]?.[0] ?? w.length
      let z = 0,
        observed = 0
      mu.fill(0)
      for (let i = start; i < end; i++) {
        const weight = 1 + tilt * edge[i] ** 2
        if (i < split) {
          observed += weight
          for (let j = 0; j < d; j++) g[j] += weight * x[width * i + j]
        } else {
          let v = 0
          for (let j = 0; j < d; j++) v += b[j] * x[width * i + j]
          z += q[i - split] = weight * w[i] * Math.exp(Math.max(-4, Math.min(4, v)))
        }
      }
      total += observed
      for (let i = split; i < end; i++) {
        const mass = q[i - split] / z,
          m = width * i
        for (let j = 0; j < d; j++) {
          const r = mass * x[m + j]
          if (!r) continue
          mu[j] += r
          const value = observed * r
          for (let k = 0; k <= j; k++) h[d * j + k] += value * x[m + k]
        }
      }
      for (let j = 0; j < d; j++) {
        g[j] -= observed * mu[j]
        for (let k = 0; k <= j; k++) h[d * j + k] -= observed * mu[j] * mu[k]
      }
    }
  }
  for (let j = 0; j < d; j++) {
    const penalty = (j < 20 ? 0.003 : 0.008) * (tilt ? 2 : 1)
    g[j] = g[j] / total - penalty * b[j]
    for (let k = 0; k <= j; k++) {
      h[d * k + j] = h[d * j + k] = h[d * j + k] / total + (j === k ? penalty : 0)
    }
  }
  // Preserve all cross-block second moments. After each 12-column
  // Makoto regression, update the other blocks' gradients with H delta.
  const bin = process.env.CLEAN_MAKOTO ?? 'research/response/target/release/response'
  const delta = vec(width)
  for (let pass = 0; pass < 2; pass++)
    for (let m = 0; m < d; m += 12) {
      const H = vec(144),
        rhs = vec(12)
      for (let j = 0; j < 12; j++) {
        const t = m + j
        if (t >= d) {
          H[13 * j] = 1
          continue
        }
        rhs[j] = g[t]
        for (let k = 0; k < d; k++) rhs[j] -= h[d * t + k] * delta[k]
        for (let k = 0; k <= j; k++) H[12 * j + k] = h[d * t + m + k]
      }
      const [fit] = JSON.parse(execFileSync(bin, [], { input: JSON.stringify([compress(H, rhs)]) }))
      for (let j = 0; j < 12 && m + j < d; j++) delta[m + j] += fit[j + 1]
    }
  for (let j = 0; j < d; j++) b[j] += 0.8 * Math.max(-1, Math.min(1, delta[j]))
  // Same displacement limit as the original rule, in local patch units.
  bound(b.subarray(12))
  assert(b.every(Number.isFinite))
}
export function train(key, tilt) {
  assert(['early', 'models'].includes(key) && [0, 20].includes(tilt))
  const through = key === 'early' ? 2015 : 2023
  const blocks = years.filter((y) => y < through).map((y) => training(key, y))
  const count = blocks.reduce((a, b) => a + b.days.reduce((s, d) => s + d[1], 0), 0)
  assert.equal(count, through === 2015 ? 19650 : 29507)
  function arm(fixed) {
    const b = vec(width)
    for (let j = 0; j < 3; j++) {
      step(blocks, b, tilt, fixed)
      console.log(key, tilt, fixed, j, new Date().toISOString())
    }
    return { linear: [...b.slice(0, 20)], evidence: [...b.slice(20, 24)], signed: [...b.slice(24)] }
  }
  return { through, count, tilt, model: arm(false), fixed: arm(true) }
}
if (import.meta.main) {
  const [key, value] = process.argv.slice(2)
  writeFileSync(folder + key + '-' + value + '.json', JSON.stringify(train(key, +value)))
}
