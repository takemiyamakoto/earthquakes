import { mkdirSync, writeFileSync, readFileSync } from 'node:fs'
import { serialize, deserialize } from 'node:v8'
import assert from 'node:assert/strict'
import { Cells } from '../src/outlook.ts'
import { mask } from '../src/learning.ts'
import { day } from '../src/feed.ts'
import { calibration } from '../src/clean-geometry.ts'
import { interval, width, transport, encoder } from '../src/support.ts'
import { prehistory, folder } from './support-prior.mjs'
import { earlier, hashes } from './novel-prepare.mjs'
import { prior } from './clean-prior.mjs'
import { cached, dir } from './clean-prefix.mjs'
import { loadPrefix } from './response-inputs.mjs'

const cells = new Cells(240)
const version = hashes(['scripts/support-sample.mjs', 'scripts/support-prior.mjs', 'src/support.ts'])
const json = (p) => JSON.parse(readFileSync(p))
export function prefix(key, year) {
  assert(['early', 'models'].includes(key) && year >= 2004 && year <= 2022 && year % 2 === 0)
  const { daysUsed, background, turns } = cached(year, key)
  const { fit } = loadPrefix(year)
  const rule = json(dir + key + '-uniform.json')
  const extra = json(dir + (key === 'early' ? 'interactions' : 'calibration') + '.json')
  const start = Date.UTC(year, 0)
  const reports = earlier().filter((r) => r.time >= start - 91 * day && r.time < Date.UTC(year + 2, 0))
  const reporting = prior(year, cells),
    history = prehistory(year)
  const basis = calibration(cells, fit, reporting, background)
  const next = transport(cells, fit, reports, background, history, reporting)
  const encode = encoder(basis, history, { base: rule.fixed, interaction: extra.fixed })
  const cols = basis.period(turns[daysUsed[0].k])
  let last, step
  return {
    daysUsed,
    frame(t) {
      const j = Math.floor(t / interval)
      if (j !== last) {
        last = j
        step = next(start + j * interval * day)
      }
      const current = step
      return (i, p, row) => encode(i, p, cols, current, row)
    },
  }
}
const N = 384
export function sample(key, year) {
  assert(key === 'models' || year < 2016)
  const { daysUsed, frame } = prefix(key, year)
  const size = daysUsed.reduce((a, d) => a + d.obs.length + N, 0)
  const x = new Float32Array(width * size),
    w = new Float64Array(size),
    edge = new Float32Array(size)
  const row = new Float64Array(width),
    q = new Float64Array(cells.n),
    buff = q.slice()
  const days = []
  let seed = year,
    idx = 0
  for (const { t, p, obs } of daysUsed) {
    const encode = frame(t)
    // Precompute static offset plus activity interactions for the actual
    // fixed reference cutoff. Sample only the integral, never the labels.
    let norm = 0
    for (let i = 0; i < p.length; i++) norm += q[i] = p[i] ? p[i] * Math.exp(encode(i, p[i], row)) : 0
    const selected = mask(q)
    let cut = Infinity,
      mass = 0
    for (let i = 0; i < p.length; i++) if (selected[i]) cut = Math.min(cut, q[i])
    for (let i = 0; i < p.length; i++) mass += buff[i] = q[i] < cut ? q[i] / cut : cut / q[i]
    function add(i, v) {
      encode(i, p[i], row)
      x.set(row, width * idx)
      w[idx] = v
      edge[idx++] = buff[i]
    }
    days.push([idx, obs.length])
    for (const i of obs) add(i, 1)
    seed = (Math.imul(1664525, seed) + 1013904223) >>> 0
    let u = seed / 2 ** 32 / N,
      z = 0
    const start = idx
    for (let i = 0; i < p.length; i++)
      if (p[i]) {
        const prob = (0.65 * q[i]) / norm + (0.35 * buff[i]) / mass
        z += prob
        while (u < z) {
          add(i, q[i] / norm / prob / N)
          u += 1 / N
        }
      }
    assert.equal(idx - start, N)
  }
  assert.equal(idx, size)
  writeFileSync(folder + key + year + '.bin', serialize({ version, days, w, x, edge }))
  console.log('sampled', key, year, size)
}
export function training(key, year) {
  const data = deserialize(readFileSync(folder + key + year + '.bin'))
  assert.deepEqual(data.version, version)
  return data
}
if (import.meta.main) {
  mkdirSync(folder, { recursive: true })
  sample(process.argv[2], +process.argv[3])
}
