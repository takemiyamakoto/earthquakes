// Sample only the normalizer. Retain every target, and compute full-grid
// rankings when scoring validation and replay. No 2024–25 data are read.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { serialize, deserialize } from 'node:v8'
import { dir, cached } from './clean-prefix.mjs'
import { hashes } from './novel-prepare.mjs'
import { prior } from './clean-prior.mjs'
import { loadPrefix } from './response-inputs.mjs'
import { Cells } from '../src/outlook.ts'
import { mask } from '../src/learning.ts'
import { calibration } from '../src/clean-geometry.ts'
const cells = new Cells(240)
const code = hashes([
  'scripts/clean-prefix.mjs',
  'scripts/clean-prior.mjs',
  'scripts/clean-labels.mjs',
  'scripts/clean-sample.mjs',
  'src/clean-geometry.ts',
])
export function windowData(year, key) {
  const { daysUsed, turns, background } = cached(year, key)
  const { fit } = loadPrefix(year)
  const basis = calibration(cells, fit, prior(year, cells), background)
  return { daysUsed, basis, period: (k) => basis.period(turns[k]) }
}
const file = (key, year) => dir + key + year + '.sample'
const N = 448
function sample(year, key) {
  assert(key === 'models' || (key === 'early' && year < 2016))
  const { daysUsed, basis, period } = windowData(year, key)
  const size = daysUsed.reduce((a, d) => a + d.obs.length + N, 0)
  const x = new Float32Array(size * 24),
    w = new Float64Array(size),
    edge = new Float32Array(size)
  const row = new Float64Array(24),
    buff = new Float64Array(cells.n)
  const days = []
  let seed = year,
    idx = 0,
    last = -1,
    dirs
  for (const { k, obs, p, t } of daysUsed) {
    if (k !== last) {
      dirs = period(k)
      last = k
    }
    const selected = mask(p)
    let cut = Infinity,
      mass = 0
    for (let i = 0; i < p.length; i++) if (selected[i]) cut = Math.min(cut, p[i])
    assert(cut > 0)
    for (let i = 0; i < p.length; i++) mass += buff[i] = p[i] < cut ? p[i] / cut : cut / p[i]
    const add = (i, v) => {
      basis.features(i, p[i], dirs, row)
      x.set(row, 24 * idx)
      edge[idx] = buff[i]
      w[idx++] = v
    }
    days.push([t, idx, obs.length])
    for (const i of obs) add(i, 1)
    seed = (Math.imul(1664525, seed) + 1013904223) >>> 0
    let u = seed / 2 ** 32 / N,
      cumulative = 0
    const start = idx
    for (let i = 0; i < p.length; i++)
      if (p[i]) {
        const q = 0.68 * p[i] + (0.32 * buff[i]) / mass
        cumulative += q
        while (u < cumulative) {
          add(i, p[i] / q / N)
          u += 1 / N
        }
      }
    assert.equal(idx - start, N)
  }
  assert.equal(idx, size)
  writeFileSync(file(key, year), serialize({ year, code, days, x, w, edge }))
  console.log('sampled', key, year, size, new Date().toISOString())
}
export function training(key, year) {
  const block = deserialize(readFileSync(file(key, year)))
  assert.deepEqual(block.code, code)
  return block
}
if (import.meta.main) sample(+process.argv[3], process.argv[2])
