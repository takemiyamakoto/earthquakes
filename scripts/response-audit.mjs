// Descriptive follow-up only. What did the frozen response do on the six
// events behind the old two-hit deficit? Never imported during training.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { firstIssue } from '../src/learning.ts'
import { day, reports } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'
import { responseReplays } from '../src/response.ts'
import { checkResponse } from './response-lock.mjs'

checkResponse()
const cells = new Cells(240)
const root = new URL('../', import.meta.url)
const read = (path) => readFileSync(new URL(path, root))
const json = (path) => JSON.parse(read('public/data/' + path + '.json'))
const raw = read('public/data/frontier.bin')
const base = Float64Array.from({ length: cells.n }, (_, i) => raw.readFloatLE(4 * (3 * cells.n + i)))
const prior = json('fixed-losses')
const archive = reports(read('data/catalog.csv').toString()).map(({ time, lat, lon, id, mag }) => ({
  time: Math.round(time * day),
  id,
  lat,
  lon,
  mag,
}))
const events = archive.filter((e) => e.time >= firstIssue)
const ready = responseReplays(
  cells,
  base,
  json('discovery-volume'),
  archive.filter((e) => e.time < firstIssue),
  events,
  Date.UTC(2026, 0),
  json('response-model'),
)
const arms = ['response', 'plain', 'frozen', 'isotropic']
const trials = Object.fromEntries(arms.map((k) => [k, ready(k)]))
function rank(p, i) {
  let r = 1
  for (let j = 0; j < p.length; j++) if (p[j] > p[i] || (p[j] === p[i] && j < i)) r++
  return r
}
const rows = prior.flips.map(({ issue, event, scores, change, cell, total }) => {
  const time = Date.parse(issue)
  const e = events.find((e) => e.id === event.id)
  assert(e.time >= time && e.time < time + day && cells.index(e.lat, e.lon) === cell)
  const ranks = Object.fromEntries(Object.entries(scores).map(([k, s]) => [k, s.rank]))
  for (const k of arms) ranks[k] = rank(trials[k].map(time), cell)
  return {
    issue,
    id: e.id,
    cell,
    lat: e.lat,
    lon: e.lon,
    change,
    ranks,
    localPct: 100 * Math.expm1(total.location),
    cutoffPct: 100 * Math.expm1(-total.cutoff),
  }
})
assert.equal(rows.length, 6)
const file = new URL('public/data/response-audit.json', root)
const body = JSON.stringify({ selected: prior.selected, rows }, null, 2) + '\n'
if (process.argv[2] === '--check') assert.equal(readFileSync(file, 'utf8'), body)
else writeFileSync(file, body)
console.table(rows.map(({ issue, id, ranks }) => ({ issue, id, ...ranks })))
