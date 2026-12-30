// Fit a correction for the recent reporting regime. The training loss
// conditions on each two-year total, using full-grid daily expected counts.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { writeFileSync, readFileSync } from 'node:fs'
import { exposure } from './support-exposure.mjs'
import { pool } from './support-validate.mjs'
import { prefix } from './support-sample.mjs'
import { folder } from './support-prior.mjs'
import { prior } from './clean-prior.mjs'
import { compress } from './train-novel.mjs'
import { Cells } from '../src/outlook.ts'
import { mask } from '../src/learning.ts'
import { maps } from '../src/support-maps.ts'
import { shiftFeatures, shiftMap, adapt } from '../src/support-shift.ts'

const cells = new Cells(240),
  n = cells.n
const vec = (d) => new Float64Array(d)
function train(key, index) {
  const years = key === 'early' ? [2016, 2018, 2020] : [2016, 2018, 2020, 2022]
  const blocks = years.map((y) => {
    const { actual, expected, support } = exposure(key, y)
    const x = vec(n * 12),
      u = vec(12),
      reporting = prior(y, cells)
    for (let i = 0; i < n; i++) {
      shiftFeatures(reporting, i, support[i], u)
      x.set(u, 12 * i)
    }
    const total = actual.reduce((s, v) => s + v, 0)
    assert(expected.every((a) => Math.abs(a.reduce((s, v) => s + v, 0) - total) < 1e-6))
    return { actual, expected, x, total }
  })
  const count = blocks.reduce((s, b) => s + b.total, 0)
  assert.equal(count, key === 'early' ? 7375 : 9857)
  function fit(arm) {
    const b = vec(12),
      q = vec(n),
      mu = vec(12)
    for (let step = 0; step < 5; step++) {
      const H = vec(144),
        g = vec(12)
      for (const { actual, expected, x, total } of blocks) {
        const p = expected[2 * index + arm]
        mu.fill(0)
        let z = 0
        for (let i = 0; i < n; i++) {
          let u = 0
          for (let j = 0; j < 12; j++) u += b[j] * x[i * 12 + j]
          z += q[i] = p[i] * Math.exp(Math.max(-2, Math.min(2, u)))
        }
        for (let i = 0; i < n; i++) {
          const mass = q[i] / z,
            r = actual[i] - total * mass
          for (let j = 0; j < 12; j++) {
            const v = x[i * 12 + j]
            mu[j] += mass * v
            g[j] += r * v
            for (let k = 0; k <= j; k++) H[12 * j + k] += total * mass * v * x[i * 12 + k]
          }
        }
        for (let j = 0; j < 12; j++) for (let k = 0; k <= j; k++) H[12 * j + k] -= total * mu[j] * mu[k]
      }
      const ridge = 0.002
      for (let j = 0; j < 12; j++) {
        g[j] = g[j] / count - ridge * b[j]
        for (let k = 0; k <= j; k++) H[12 * j + k] = H[12 * j + k] / count + (j === k ? ridge : 0)
      }
      const bin = process.env.CLEAN_MAKOTO ?? 'research/response/target/release/response'
      const [result] = JSON.parse(execFileSync(bin, [], { input: JSON.stringify([compress(H, g)]) }))
      for (let j = 0; j < 12; j++) b[j] += 0.85 * result[j + 1]
    }
    return [...b]
  }
  return { years, count, model: fit(0), fixed: fit(1) }
}
function validate(b, shift) {
  const { daysUsed, frame } = prefix('early', 2022)
  const first = daysUsed[0],
    encode = frame(first.t),
    row = vec(36)
  const calibration = shiftMap(
    prior(2022, cells),
    (i) => {
      encode(i, first.p[i] || 1 / n, row)
      return row[12]
    },
    shift,
  )
  const scores = {}
  for (const { obs, t, p } of daysUsed) {
    const all = adapt(maps(p, frame(t), b), calibration)
    for (const [k, q] of Object.entries(all)) {
      const area = mask(q),
        s = (scores[k] ??= { hits: 0, n: 0, log: 0 })
      for (const i of obs) {
        s.hits += area[i]
        s.log += Math.log(q[i])
        s.n++
      }
    }
    if (t % 200 === 0) console.log('shift', t, new Date().toISOString())
  }
  for (const v of Object.values(scores)) {
    assert.equal(v.n, 2482)
    v.log /= v.n
  }
  return scores
}
export function decision() {
  const { pick } = pool()
  const s = JSON.parse(readFileSync(folder + 'shift-validation.json'))
  assert.equal(s.pick, pick)
  return { ...s, final: s.use ? train('models', pick === 20 ? 1 : 0) : null }
}
if (import.meta.main) {
  const v = pool(),
    pick = v.pick,
    i = pick === 20 ? 1 : 0
  const early = train('early', i)
  const results = validate(v.rules[i], early)
  const old = v.windows.at(-1).scores[i].full
  const use = results.full.log > old.log / old.n && results.full.hits > old.hits
  writeFileSync(folder + 'shift-validation.json', JSON.stringify({ pick, early, results, use }))
  console.table(results)
  console.log({ pick, use })
}
