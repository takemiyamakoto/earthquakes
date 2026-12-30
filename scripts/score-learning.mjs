// Daily, chronological replay. A separate experiment from the two-year
// static leaderboard. Never query the network or read the reserved year.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { reports, day } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'
import { spatialKernel } from '../src/learning-geometry.ts'
import { arms, firstIssue, replay, mask } from '../src/learning.ts'
import { endOfArchive } from '../src/learning-data.ts'

const folder = new URL('../', import.meta.url)
const read = (path) => readFileSync(new URL(path, folder))
const hash = (raw) => createHash('sha256').update(raw).digest('hex')
const source = [
  'src/learning.ts',
  'src/feed.ts',
  'src/outlook.ts',
  'src/catalog.ts',
  'src/patches.ts',
  'src/learning-geometry.ts',
  'src/learning-data.ts',
  'scripts/score-learning.mjs',
]
const inputs = [
  'data/catalog.csv',
  'data/confirm-2026.csv',
  'public/data/stable.bin',
  'public/data/frontier.bin',
  'public/data/direct-volume.json',
]
const digests = (files) => Object.fromEntries(files.map((name) => [name, hash(read(name))]))
const file = 'public/data/learning-score.json'
const cells = new Cells(240)
function block(name, index) {
  const raw = read('public/data/' + name + '.bin')
  return Float32Array.from({ length: cells.n }, (_, i) => raw.readFloatLE((i + index * cells.n) * 4))
}
const seeds = { stable: block('stable', 0), muted: block('stable', 3) }
const baselines = { stable: seeds.stable, combined: block('frontier', 3) }
const fit = JSON.parse(read('public/data/direct-volume.json'))
const inputsSha256 = digests(inputs)
const lock = JSON.parse(read('public/data/stable-lock.json'))
assert.equal(inputsSha256[inputs[0]], lock.catalogSha256)
assert.equal(inputsSha256[inputs[2]], lock.mapsSha256)
assert.equal(inputsSha256[inputs[3]], lock.priorSha256[inputs[3]])
const catalog = read(inputs[0]).toString()
const year = read(inputs[1]).toString()
// Depth is restricted to this retrospective sensitivity calculation.
// It is never passed to the daily learner or the updater.
const ten = new Set(
  [catalog, year].flatMap((csv) =>
    csv
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .filter((line) => +line.split(',', 6)[4] === 10)
      .map((line) => line.split(',')[0]),
  ),
)
const archive = reports(catalog)
  .concat(reports(year))
  .map(({ time, id, lat, lon, mag }) => ({ time: Math.round(time * day), id, lat, lon, mag }))
const history = archive.filter((e) => e.time < firstIssue)
const observations = archive.filter((e) => e.time >= firstIssue)
function published(p) {
  const map = p instanceof Float64Array ? p : Float64Array.from(p)
  let sum = 0
  for (let i = 0; i < map.length; i++) {
    if (!(map[i] > 0)) throw Error('Invalid daily map')
    sum += map[i]
  }
  assert(Math.abs(sum - 1) < 1e-6)
  const hit = mask(map)
  return (i) => ({ hit: hit[i], log: Math.log(map[i]) })
}
const fixed = Object.fromEntries(Object.entries(baselines).map(([k, p]) => [k, published(p)]))
const rows = [],
  months = new Map()
const iso = (t) => new Date(t).toISOString().slice(0, 10)
const seen = new Set()
const learned = replay(cells, seeds, spatialKernel(cells, fit), history, observations, endOfArchive, (f) => {
  const maps = { ...fixed }
  for (const key of arms) maps[key] = published(f.issue[key].map())
  const month = iso(f.time).slice(0, 7)
  if (!months.has(month)) months.set(month, { issue: iso(f.time), ...f.issue.learning.shares })
  for (const [j, i] of f.cells.entries()) {
    const id = f.events[j].id,
      key = month + '/' + i
    const scores = Object.fromEntries(Object.entries(maps).map(([name, score]) => [name, score(i)]))
    rows.push({ month, first: !seen.has(key), ten: ten.has(id), scores })
    seen.add(key)
  }
})
const sum = (a, f) => a.reduce((n, x) => n + f(x), 0)
const names = [...arms, ...Object.keys(baselines)]
function summarize(list) {
  return {
    events: list.length,
    ...Object.fromEntries(
      names.map((k) => [
        k,
        { hits: sum(list, (r) => r.scores[k].hit), log: sum(list, (r) => r.scores[k].log) / list.length },
      ]),
    ),
  }
}
// Pair by calendar month so that nearby events on successive days move
// together. These are descriptive intervals for previously seen years.
function paired(list, key) {
  const d = (r) => r.scores.learning.hit - r.scores[key].hit
  const map = new Map()
  for (const r of list) {
    if (!map.has(r.month)) map.set(r.month, { n: 0, hit: 0, log: 0 })
    const b = map.get(r.month)
    b.n++
    b.hit += d(r)
    b.log += r.scores.learning.log - r.scores[key].log
  }
  const bins = [...map.values()],
    hit = [],
    log = []
  let seed = 1241
  for (let j = 0; j < 2000; j++) {
    let n = 0,
      h = 0,
      l = 0
    for (let k = 0; k < bins.length; k++) {
      seed = (Math.imul(1664525, seed) + 1013904223) >>> 0
      const b = bins[Math.floor((seed / 2 ** 32) * bins.length)]
      n += b.n
      h += b.hit
      l += b.log
    }
    hit.push(h / n)
    log.push(l / n)
  }
  function interval(v) {
    v.sort((a, b) => a - b)
    return [v[50], v[1949]]
  }
  return {
    gained: list.filter((r) => d(r) > 0).length,
    lost: list.filter((r) => d(r) < 0).length,
    hitRate: interval(hit),
    log: interval(log),
  }
}
function study(list) {
  return {
    all: summarize(list),
    first: summarize(list.filter((r) => r.first)),
    withoutTen: summarize(list.filter((r) => !r.ten)),
    comparisons: Object.fromEntries(names.slice(1).map((k) => [k, paired(list, k)])),
  }
}
const replayYears = rows.filter((r) => r.month < '2026')
assert.equal(replayYears.length, 6382)
assert.equal(rows.length, 9749)
const out = {
  inputsSha256,
  codeSha256: digests(source),
  firstIssue: iso(firstIssue),
  endExclusive: iso(endOfArchive),
  history: history.length,
  selected: Math.ceil(0.05 * cells.n),
  replay: study(replayYears),
  extension: study(rows.filter((r) => r.month >= '2026')),
  years: Object.fromEntries(
    [2024, 2025, 2026].map((y) => [y, summarize(rows.filter((r) => r.month.startsWith(y)))]),
  ),
  months: [...months].map(([m, v]) => ({
    ...v,
    beta: learned.states.get(Date.parse(v.issue)).learning.beta,
    scores: summarize(rows.filter((r) => r.month === m)),
  })),
  latest: {
    beta: learned.states.get(endOfArchive).learning.beta,
    shares: learned.frame(endOfArchive).issue.learning.shares,
  },
}
assert.equal(out.replay.all.stable.hits, 5700)
assert.equal(out.replay.all.combined.hits, 5713)
const body = JSON.stringify(out, null, 2) + '\n'
if (process.argv[2] === '--check') assert.equal(hash(read(file)), hash(body), 'Daily replay changed')
else writeFileSync(new URL(file, folder), body)
for (const period of ['replay', 'extension']) console.log(period, out[period].all)
