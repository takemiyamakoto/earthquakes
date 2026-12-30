// Build examples only from completed, pre-2024 two-year forecasts. Every
// positive is retained. The negative samples estimate a daily integral.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { serialize, deserialize } from 'node:v8'
import { day } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'
import { mask } from '../src/learning.ts'
import { encoder } from '../src/support.ts'
import { calibration } from '../src/clean-geometry.ts'
import { shiftMap } from '../src/support-shift.ts'
import { activity, gatedField } from '../src/gate-field.ts'
import { predictors, dimensions } from '../src/gate-features.ts'
import { loadPrefix } from './response-inputs.mjs'
import { earlier, hashes } from './novel-prepare.mjs'
import { cached, dir } from './clean-prefix.mjs'
import { prior } from './clean-prior.mjs'
import { prehistory } from './support-prior.mjs'
const cells = new Cells(240),
  n = cells.n
export const folder = '.cache/footprint/conditional/'
const json = (p) => JSON.parse(readFileSync(p))
const reference = json('public/data/support-model.json')
export const trainYears = (key) => (key === 'early' ? [2016, 2018, 2020] : [2016, 2018, 2020, 2022])
const file = (key, y) => folder + key + '-' + y + '.sample'
const quality = (y) => folder + 'quality-' + y + '.bin'
const signature = (key, y) =>
  hashes([
    'scripts/gate-data.mjs',
    'src/gate-features.ts',
    'src/gate-field.ts',
    'scripts/gate-quality.mjs',
    quality(y),
    'public/data/support-model.json',
    dir + key + '-uniform.json',
    dir + (key === 'early' ? 'interactions' : 'calibration') + '.json',
  ])
export function prepare(key, y) {
  assert(['early', 'models'].includes(key) && [2016, 2018, 2020, 2022].includes(y))
  const { daysUsed, background, turns } = cached(y, key)
  const { fit } = loadPrefix(y)
  const rule = json(dir + key + '-uniform.json'),
    extra = json(dir + (key === 'early' ? 'interactions' : 'calibration') + '.json')
  const b = key === 'early' ? reference.validation.rules.find((r) => r.tilt === reference.tilt) : reference
  const shift = key === 'early' ? reference.shift.early : reference.shift.final
  assert.equal(b.through, key === 'early' ? 2015 : 2023)
  assert.equal(shift.years.at(-1), key === 'early' ? 2020 : 2022)
  const start = Date.UTC(y, 0),
    end = Date.UTC(y + 2, 0)
  const reports = earlier().filter((e) => e.time >= start - 91 * day && e.time < end)
  const reporting = prior(y, cells),
    history = prehistory(y)
  const observability = new Float32Array(Uint8Array.from(readFileSync(quality(y))).buffer)
  assert(observability.length === 12 * n && observability.every(Number.isFinite))
  const basis = calibration(cells, fit, reporting, background)
  const encode = encoder(basis, history, { base: rule.fixed, interaction: extra.fixed })
  // Only level features are in the starting probability. Old deformation
  // columns are ignored, as in the archived 'updates off' control.
  const cols = basis.period(turns[daysUsed[0].k])
  const field = gatedField(cells, fit, reports, background, history, reporting, b.model.signed, start)
  const signals = activity(cells, reports, start, end)
  const scratch = new Float64Array(36)
  const initial = field(start)
  const [factors] = shiftMap(
    reporting,
    (i) => {
      encode(i, 1 / n, cols, initial.state, scratch)
      return scratch[12]
    },
    shift,
  )
  function frame({ t, p }) {
    const { state, features } = field(start + t * day)
    const recent = signals(t)
    const q = new Float64Array(n)
    let sum = 0
    for (let i = 0; i < n; i++) {
      if (!p[i]) continue
      const base = encode(i, p[i], cols, state, scratch)
      let l = 0
      for (let j = 0; j < 20; j++) l += b.model.linear[j] * scratch[j]
      sum += q[i] = p[i] * Math.exp(base) * Math.exp(Math.min(4, Math.max(-4, l)))
    }
    let z = 0
    for (let i = 0; i < n; i++) z += q[i] = (q[i] / sum) * factors[i]
    for (let i = 0; i < n; i++) q[i] /= z
    const row = (i, x) => predictors(i, q[i], observability, recent, reporting, history, features, x)
    return { q, row }
  }
  return { daysUsed, frame }
}
const N = 640
function sample(key, year) {
  assert(trainYears(key).includes(year))
  const { daysUsed, frame } = prepare(key, year)
  const length = daysUsed.reduce((s, d) => s + d.obs.length + N, 0)
  const x = new Float32Array(dimensions * length),
    w = new Float64Array(length),
    edge = new Float32Array(length)
  const scratch = new Float64Array(dimensions),
    buff = new Float64Array(n),
    days = []
  let index = 0,
    seed = year
  for (const d of daysUsed) {
    const { q, row } = frame(d),
      selected = mask(q)
    let cutoff = 1,
      norm = 0
    for (let i = 0; i < n; i++) if (selected[i]) cutoff = Math.min(cutoff, q[i])
    for (let i = 0; i < n; i++) norm += buff[i] = q[i] < cutoff ? q[i] / cutoff : cutoff / q[i]
    function add(i, weight) {
      assert(q[i] > 0)
      row(i, scratch)
      x.set(scratch, index * dimensions)
      edge[index] = buff[i]
      w[index++] = weight
    }
    days.push([index, d.obs.length])
    for (const i of d.obs) add(i, 1)
    const from = index
    seed = (Math.imul(1664525, seed) + 1013904223) >>> 0
    let pos = seed / (2 ** 32 * N),
      z = 0
    for (let i = 0; i < n; i++)
      if (q[i]) {
        const mass = 0.6 * q[i] + (0.4 * buff[i]) / norm
        z += mass
        while (pos < z) {
          add(i, q[i] / mass / N)
          pos += 1 / N
        }
      }
    assert.equal(index - from, N)
    if (d.t % 300 === 0) console.log('issue', key, year, d.t, new Date().toISOString())
  }
  assert.equal(index, length)
  const version = signature(key, year)
  writeFileSync(file(key, year), serialize({ version, key, year, days, x, w, edge }))
  console.log('sample', key, year, length)
}
export function training(key, y) {
  const r = deserialize(readFileSync(file(key, y)))
  assert.deepEqual([r.key, r.year, r.version], [key, y, signature(key, y)])
  return r
}
if (import.meta.main) {
  mkdirSync(folder, { recursive: true })
  sample(process.argv[2], +process.argv[3])
}
