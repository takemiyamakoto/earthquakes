// Learn patch-motion coefficients by passing the joint local objective
// for conditional likelihood and smooth top-area coverage to Makoto.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { compress } from './train-novel.mjs'
import { dir, years } from './warp-prefix.mjs'
import { moments } from './warp-moments.mjs'
import { validate } from '../src/warp-maps.ts'
import { width as d } from '../src/warp-field.ts'

const file = (k) => dir + k + '-fit.json'
export const rules = (key) => JSON.parse(readFileSync(file(key)))
export function train(key) {
  assert(['early', 'models'].includes(key))
  const sources = years.filter((y) => key === 'models' || y < 2022).map((y) => moments(key, y))
  const n = sources.reduce((s, b) => s + b[0].n, 0)
  assert.equal(n, key === 'models' ? 9857 : 7375)
  const out = fit(key, sources)
  // Fit the new step without each block. Estimate how much of that
  // proposed movement transfers to the omitted forecasts, using the
  // likelihood derivative and curvature of that block.
  const left = sources.map((_, i) =>
    fit(
      key,
      sources.filter((_, j) => i !== j),
    ),
  )
  const calibrated = out.slice(0, 3).map((rule, j) => {
    const folds = sources.map((rows, i) => {
      const { g, h } = rows[0],
        w = left[i][j].weights
      let linear = 0,
        quadratic = 0
      for (let k = 0; k < d; k++) {
        linear += w[k] * g[k]
        for (let l = 0; l <= k; l++) quadratic += (k === l ? 1 : 2) * h[d * k + l] * w[k] * w[l]
      }
      return { linear, quadratic }
    })
    const gain = folds.reduce((s, a) => s + a.linear, 0)
    const information = folds.reduce((s, a) => s + a.quadratic, 0)
    const scale = information > 0 ? Math.max(0, Math.min(1, gain / information)) : 0
    console.log(key, rule.emphasis, 'transfer', scale)
    return { ...rule, weights: rule.weights.map((a) => a * scale), scale, folds }
  })
  out.push(...calibrated)
  for (const b of out) validate(b)
  writeFileSync(file(key), JSON.stringify(out))
}
function fit(key, sources) {
  const n = sources.reduce((s, b) => s + b[0].n, 0)
  const plans = []
  for (const tail of [0, 0.25])
    for (const emphasis of [0, 8, 32]) {
      const H = new Float64Array(d * d),
        g = new Float64Array(d)
      for (const rows of sources) {
        const b = rows.find((r) => r.tail === tail)
        for (let j = 0; j < d; j++) {
          g[j] += (b.g[j] + emphasis * b.rg[j]) / n
          for (let k = 0; k <= j; k++) {
            const l = j * d + k
            H[l] += (b.h[l] + emphasis * b.rh[l]) / n
          }
        }
      }
      for (let j = 0; j < d; j++) H[13 * j] = H[13 * j] * 1.15 + 0.0005 * (1 + 0.04 * emphasis)
      plans.push({ tail, emphasis, job: compress(H, g) })
    }
  const bin = process.env.CLEAN_MAKOTO ?? 'research/response/target/release/response'
  const fits = JSON.parse(execFileSync(bin, [], { input: JSON.stringify(plans.map((p) => p.job)) }))
  return plans.map(({ tail, emphasis }, i) => {
    const coeff = fits[i].slice(1)
    // Each of the 12 directions has norm at most one per patch.
    // This global trust region therefore bounds every displacement.
    const norm = coeff.reduce((s, x) => s + Math.abs(x), 0)
    const weights = coeff.map((x) => x * Math.min(1, 2 / norm))
    const rule = { through: key === 'models' ? 2023 : 2021, n, tail, emphasis, weights }
    validate(rule)
    return rule
  })
}
if (import.meta.main) train(process.argv[2])
