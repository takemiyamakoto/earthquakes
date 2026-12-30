// Matched daily controls for the four pre-2024 two-year validation windows.
// Replay uses elapsed UTC days. Shift the origin so the existing daily
// learner sees the same history length and exactly the original event ages.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { loadPrefix } from './response-inputs.mjs'
import { day, reports } from '../src/feed.ts'
import { firstIssue, mask, replay } from '../src/learning.ts'
import { spatialKernel } from '../src/learning-geometry.ts'
import { Cells } from '../src/outlook.ts'

const url = (path) => new URL('../' + path, import.meta.url)
const read = (path) => readFileSync(url(path))
const sha = (x) => createHash('sha256').update(x).digest('hex')
const raw = read('.cache/footprint/geometry.csv')
const catalog = reports(raw.toString()).map(({ time, lat, lon, mag, id }) => ({
  time: Math.round(time * day),
  lat,
  lon,
  mag,
  id,
}))
assert(catalog.every((e) => e.time < firstIssue && e.mag >= 4.8))
const cells = new Cells(240)
const keys = ['constant', 'learning', 'radial']
const tally = () => Object.fromEntries(keys.map((k) => [k, { hits: 0, log: 0 }]))
const digests = {}
function pair(year) {
  const { fit, base, history, events, digests: inputs } = loadPrefix(year)
  assert.equal(sha(raw), inputs['geometry.csv'])
  Object.assign(digests, inputs)
  const from = Date.UTC(year - 9, 0),
    start = Date.UTC(year, 0),
    end = Date.UTC(year + 2, 0)
  assert.equal(start - from, firstIssue - Date.UTC(2015, 0))
  assert.equal(fit.fit.years[1], year - 1)
  assert(end <= firstIssue)
  const prior = catalog.filter((e) => e.time >= from && e.time < start)
  assert.deepEqual(
    prior.filter((e) => e.time >= start - 180 * day),
    history,
  )
  const shift = (e) => ({ ...e, time: firstIssue + (e.time - start) })
  const combined = Float32Array.from(base)
  const scores = tally()
  let n = 0
  replay(
    cells,
    { stable: combined, muted: combined },
    spatialKernel(cells, fit),
    prior.map(shift),
    events.map(shift),
    firstIssue + (end - start),
    (f) => {
      n += f.cells.length
      for (const k of keys) {
        const map = f.issue[k].map()
        const hit = mask(map)
        for (const i of f.cells) {
          scores[k].hits += hit[i]
          scores[k].log += Math.log(map[i])
        }
      }
    },
  )
  assert.equal(n, events.length)
  for (const k of keys) scores[k].log /= n
  const result = { year, prior: prior.length, recent: history.length, events: n, ...scores }
  console.log(result)
  return result
}
const pairs = [2016, 2018, 2020, 2022].map(pair)
const pooled = { events: pairs.reduce((s, p) => s + p.events, 0), ...tally() }
for (const p of pairs)
  for (const k of keys) {
    pooled[k].hits += p[k].hits
    pooled[k].log += (p[k].log * p.events) / pooled.events
  }
const code = [
  'scripts/response-reference.mjs',
  'scripts/response-inputs.mjs',
  'src/feed.ts',
  'src/learning.ts',
  'src/learning-data.ts',
  'src/learning-geometry.ts',
  'src/outlook.ts',
  'src/patches.ts',
  'src/catalog.ts',
]
const result = {
  note: 'Validation only. Each two-year daily replay restarts with Combined for both background maps, the pre-issue initial geometry and nine years of magnitude history. Only the last 180 days supply recent sources.',
  selected: Math.ceil(cells.n * 0.05),
  pooled,
  pairs,
  inputsSha256: digests,
  codeSha256: Object.fromEntries(code.map((path) => [path, sha(read(path))])),
}
const output = url('public/data/response-reference.json')
const body = JSON.stringify(result, null, 2) + '\n'
if (process.argv[2] === '--check') assert.equal(sha(readFileSync(output)), sha(body))
else writeFileSync(output, body)
console.log('Pooled', pooled)
