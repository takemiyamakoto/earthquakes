// Follow-up on 2004–15 and 2016–23 only. Keep the original scores.
// Add a calibration on interactions between reporting, depth and activity.
// Do not open any test outcome unless this beats both the previous model
// and the new controls on both measures in the earlier validation.
import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { dir } from './clean-prefix.mjs'
import { training, windowData } from './clean-sample.mjs'
import { compress } from './train-novel.mjs'
import { mask } from '../src/learning.ts'
const read = (k) => JSON.parse(readFileSync(dir + k + '.json'))
const vec = (n) => new Float64Array(n)
const coeff = (r) => [...r.level, ...r.shape]
import { lift } from '../src/clean-lift.ts'
const clip = (v) => Math.max(-5, Math.min(5, v))
const fit = read('early-uniform')
function adjust(blocks, rule) {
  const b = coeff(rule),
    beta = vec(12)
  const u = vec(12),
    score = vec(512)
  for (let step = 0; step < 5; step++) {
    const H = vec(144),
      g = vec(12),
      mu = vec(12)
    let n = 0
    for (const { x, w, days, edge } of blocks)
      for (const [t, start, count] of days) {
        const a = start + count
        mu.fill(0)
        let z = 0,
          target = 0
        for (let i = start; i < a + 448; i++) {
          const m = 24 * i
          lift(x, m, u)
          const tilt = 1 + 2 * edge[i]
          if (i < a) {
            target += tilt
            for (let k = 0; k < 12; k++) g[k] += tilt * u[k]
          } else {
            let v = 0
            for (let k = 0; k < 24; k++) v += b[k] * x[m + k]
            for (let k = 0; k < 12; k++) v += beta[k] * u[k]
            z += score[i - a] = w[i] * tilt * Math.exp(clip(v))
          }
        }
        n += target
        for (let i = a; i < a + 448; i++) {
          lift(x, 24 * i, u)
          const v = score[i - a] / z
          for (let k = 0; k < 12; k++) {
            const r = v * u[k]
            mu[k] += r
            for (let l = 0; l <= k; l++) H[12 * k + l] += target * r * u[l]
          }
        }
        for (let k = 0; k < 12; k++) {
          g[k] -= target * mu[k]
          for (let l = 0; l <= k; l++) H[12 * k + l] -= target * mu[k] * mu[l]
        }
      }
    for (let k = 0; k < 12; k++) {
      g[k] = g[k] / n - 0.003 * beta[k]
      for (let l = 0; l <= k; l++) H[12 * k + l] = H[12 * k + l] / n + (k === l ? 0.003 : 0)
    }
    const [r] = JSON.parse(
      execFileSync(process.env.CLEAN_MAKOTO ?? 'research/response/target/release/response', [], {
        input: JSON.stringify([compress(H, g)]),
      }),
    )
    for (let k = 0; k < 12; k++) beta[k] += 0.75 * r[k + 1]
  }
  return [...beta]
}
function trial(year) {
  assert([2016, 2018, 2020, 2022].includes(year))
  const { model, fixed } = read('interactions')
  const { daysUsed, basis, period } = windowData(year, 'early')
  const moving = coeff(fit.model),
    base = fit.fixed.level
  const s = ['moving', 'off', 'refit', 'historical'].map(() => ({ n: 0, hits: 0, log: 0 }))
  const maps = s.map(() => vec(daysUsed[0].p.length))
  const x = vec(24),
    u = vec(12)
  let last = -1,
    dirs
  for (const { k, obs, p, t } of daysUsed) {
    if (k !== last) {
      last = k
      dirs = period(k)
    }
    const sum = vec(4)
    for (let i = 0; i < p.length; i++) {
      if (!p[i]) {
        for (const map of maps) map[i] = 0
        continue
      }
      basis.features(i, p[i], dirs, x)
      lift(x, 0, u)
      let y = 0,
        z = 0,
        v = 0,
        h = 0
      for (let j = 0; j < 12; j++) {
        y += x[j] * moving[j] + u[j] * model[j]
        z += x[j] * base[j] + u[j] * fixed[j]
        if (j < 6) h += x[12 + j] * moving[12 + j]
        else v += x[12 + j] * moving[12 + j]
      }
      sum[0] += maps[0][i] = p[i] * Math.exp(clip(y + h + v))
      sum[1] += maps[1][i] = p[i] * Math.exp(clip(y))
      sum[2] += maps[2][i] = p[i] * Math.exp(clip(z))
      sum[3] += maps[3][i] = p[i] * Math.exp(clip(y + h))
    }
    for (const [j, map] of maps.entries()) {
      const a = mask(map)
      for (const i of obs) {
        s[j].n++
        s[j].hits += a[i]
        s[j].log += Math.log(map[i] / sum[j])
      }
    }
    if (t % 250 === 0) console.log(year, t, new Date().toISOString())
  }
  writeFileSync(dir + 'interaction-' + year + '.json', JSON.stringify(s))
}
if (import.meta.main) {
  const key = process.argv[2]
  if (key === 'train') {
    const blocks = [2004, 2006, 2008, 2010, 2012, 2014].map((y) => training('early', y))
    const result = { model: adjust(blocks, fit.model), fixed: adjust(blocks, fit.fixed) }
    writeFileSync(dir + 'interactions.json', JSON.stringify(result))
  } else if (key === 'pool' || key === 'models') {
    const scores = [2016, 2018, 2020, 2022].map((year) => read('interaction-' + year))
    const results = scores[0].map((_, j) => {
      const sum = (k) => scores.reduce((s, rows) => s + rows[j][k], 0)
      assert.equal(sum('n'), 9857)
      return { hits: sum('hits'), log: sum('log') / 9857 }
    })
    const [moving, ...controls] = results
    const pass = [...controls, { hits: 9389, log: -7.599105612586402 }].every(
      (c) => c.hits < moving.hits && c.log < moving.log,
    )
    console.log({ results, pass })
    if (key === 'models') {
      assert(pass, 'Follow-up failed validation')
      const blocks = Array.from({ length: 10 }, (_, j) => training('models', 2004 + 2 * j))
      const final = read('models-uniform')
      assert.equal(final.count, 29507)
      const result = {
        through: 2023,
        count: final.count,
        model: adjust(blocks, final.model),
        fixed: adjust(blocks, final.fixed),
        validation: {
          order: ['moving', 'off', 'refitted', 'staticUpdate'],
          results,
          windows: scores,
          early: read('interactions'),
          pass,
        },
      }
      writeFileSync(dir + 'calibration.json', JSON.stringify(result, null, 2) + '\n')
    }
  } else trial(+key)
}
