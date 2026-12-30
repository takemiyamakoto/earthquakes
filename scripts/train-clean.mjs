// Conditional likelihood among first, non-10-km reports. Integrate each
// day's map separately. Each Newton block is fitted by pinned Makoto Learn.
import { execFileSync } from 'node:child_process'
import { writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { dir } from './clean-prefix.mjs'
import { training } from './clean-sample.mjs'
import { years } from './response-prepare.mjs'
import { compress } from './train-novel.mjs'
import { scale } from '../src/novel-geometry.ts'

export const plans = { uniform: [Infinity, 0], recent: [5, 0], boundary: [5, 4] }
const vec = (n) => new Float64Array(n)
export function bound(b) {
  let v = 0
  for (let j = 12; j < 24; j += 3) v += Math.max(Math.abs(b[j]), Math.abs(b[j + 1]), Math.abs(b[j + 2]))
  const ratio = Math.min(1, 1.5 / (scale * v))
  for (let j = 12; j < 24; j++) b[j] *= ratio
  return b
}
function solve(H, g) {
  const job = compress(H, g)
  const bin = process.env.CLEAN_MAKOTO ?? 'research/response/target/release/response'
  const [b] = JSON.parse(execFileSync(bin, [], { input: JSON.stringify([job]) }))
  return b.slice(1)
}

// A fixed near-cutoff tilt is applied to both the outcome and its
// integration measure. Its normalizer must change with the fitted rule.
function step(blocks, b, offset, [half, edge], through) {
  const H = vec(144),
    g = vec(12),
    mu = vec(12),
    work = vec(1024)
  let total = 0
  for (const { x, days, w, year, edge: e } of blocks) {
    for (let d = 0; d < days.length; d++) {
      const [t, start, count] = days[d],
        a = start + count
      const end = d + 1 === days.length ? w.length : days[d + 1][1]
      const age = 2 ** ((year + t / 365.25 - through - 1) / half)
      let positives = 0,
        norm = 0
      mu.fill(0)
      for (let i = start; i < a; i++) {
        const h = age * (1 + edge * e[i])
        positives += h
        for (let k = 0; k < 12; k++) g[k] += h * x[24 * i + offset + k]
      }
      total += positives
      for (let i = a; i < end; i++) {
        let v = 0
        for (let k = 0; k < 24; k++) v += b[k] * x[24 * i + k]
        norm += work[i - a] = w[i] * (1 + edge * e[i]) * Math.exp(Math.min(5, Math.max(-5, v)))
      }
      for (let i = a; i < end; i++) {
        const weight = work[i - a] / norm,
          m = 24 * i + offset
        for (let j = 0; j < 12; j++) {
          const v = weight * x[m + j]
          if (v === 0) continue
          mu[j] += v
          const r = v * positives
          for (let k = 0; k <= j; k++) H[12 * j + k] += r * x[m + k]
        }
      }
      for (let j = 0; j < 12; j++) {
        g[j] -= positives * mu[j]
        for (let k = 0; k <= j; k++) H[12 * j + k] -= positives * mu[j] * mu[k]
      }
    }
  }
  const ridge = offset === 0 ? 0.0015 : 0.005
  for (let j = 0; j < 12; j++) {
    g[j] = g[j] / total - ridge * b[offset + j]
    for (let k = 0; k <= j; k++) H[12 * j + k] = H[12 * j + k] / total + (j === k ? ridge : 0)
  }
  const delta = solve(H, g)
  for (let j = 0; j < 12; j++) b[offset + j] += 0.8 * Math.max(-1.5, Math.min(1.5, delta[j]))
  return bound(b)
}
export function train(key, name) {
  const plan = plans[name]
  assert(plan && ['early', 'models'].includes(key))
  const through = key === 'early' ? 2015 : 2023
  const blocks = years.filter((y) => y < through).map((y) => training(key, y))
  const count = blocks.reduce((n, b) => n + b.days.reduce((v, d) => v + d[2], 0), 0)
  assert.equal(count, key === 'early' ? 19650 : 29507)
  const fixed = vec(24)
  for (let i = 0; i < 5; i++) step(blocks, fixed, 0, plan, through)
  const b = fixed.slice()
  for (let i = 0; i < 4; i++) {
    step(blocks, b, 12, plan, through)
    step(blocks, b, 0, plan, through)
    console.log(name, key, i, ...Array.from(b.slice(12), (x) => x.toFixed(3)))
  }
  const rule = (v) => ({ level: [...v.slice(0, 12)], shape: [...v.slice(12)] })
  const result = { through, count, name, model: rule(b), fixed: rule(fixed) }
  if (key === 'models') {
    // A third control removes even the two static depth-marked columns.
    // This is a fresh regression on reporting, earlier activity and base rate.
    for (const { x } of blocks) for (let j = 0; j < x.length; j += 24) x[j + 8] = x[j + 9] = 0
    const reports = vec(24)
    for (let i = 0; i < 5; i++) step(blocks, reports, 0, plan, through)
    reports[8] = reports[9] = 0
    result.reportingOnly = rule(reports)
  }
  return result
}
if (import.meta.main) {
  const [key, name] = process.argv.slice(2)
  writeFileSync(dir + key + '-' + name + '.json', JSON.stringify(train(key, name)))
}
