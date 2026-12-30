// Retain annual expected mass, not event-level residuals of a chosen
// region. Accumulate both tilts and fixed refits for a fair comparison.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { deserialize, serialize } from 'node:v8'
import { prefix } from './support-sample.mjs'
import { folder } from './support-prior.mjs'
import { weights } from '../src/support-maps.ts'
import { width } from '../src/support.ts'
const file = (key, year) => folder + 'exposure-' + key + year + '.bin'
const rules = (key) => [0, 20].map((tilt) => JSON.parse(readFileSync(folder + key + '-' + tilt + '.json')))
function run(key, year) {
  assert([2016, 2018, 2020, 2022].includes(year))
  const { frame, daysUsed } = prefix(key, year)
  const fits = rules(key),
    b = fits.flatMap((v) => [weights(v.model), weights(v.fixed)])
  const n = daysUsed[0].p.length,
    actual = new Float64Array(n),
    support = actual.slice()
  const expected = b.map(() => actual.slice()),
    work = b.map(() => actual.slice())
  const x = new Float64Array(width)
  for (const { t, p, obs } of daysUsed) {
    const encode = frame(t),
      total = new Float64Array(4)
    for (const i of obs) actual[i]++
    for (let i = 0; i < n; i++) {
      if (!p[i]) continue
      const base = p[i] * Math.exp(encode(i, p[i], x))
      support[i] = x[12]
      for (let a = 0; a < 4; a++) {
        let u = 0
        for (let j = 0; j < (a % 2 ? 20 : width); j++) u += x[j] * b[a][j]
        total[a] += work[a][i] = base * Math.exp(Math.max(-4, Math.min(4, u)))
      }
    }
    for (let j = 0; j < 4; j++) {
      const factor = obs.length / total[j]
      for (let i = 0; i < n; i++) if (p[i]) expected[j][i] += factor * work[j][i]
    }
  }
  writeFileSync(file(key, year), serialize({ actual, support, expected, year, key, fits }))
  console.log('residuals', key, year, new Date().toISOString())
}
export function exposure(key, year) {
  const w = deserialize(readFileSync(file(key, year)))
  assert.deepEqual(w.fits, rules(key))
  assert.equal(w.year, year)
  assert.equal(w.key, key)
  return w
}
if (import.meta.main) run(process.argv[2], +process.argv[3])
