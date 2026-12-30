// Offline daily replay. Each issue is scored before the learner sees that day's events.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { reports, day } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'
import { firstIssue, mask } from '../src/learning.ts'
import { endOfArchive } from '../src/learning-data.ts'

const folder = new URL('../', import.meta.url)
const read = (path) => readFileSync(new URL(path, folder))
const hash = (raw) => createHash('sha256').update(raw).digest('hex')
const digests = (files) => Object.fromEntries(files.map((name) => [name, hash(read(name))]))
const file = 'public/data/deform-score.json'
const reference = 'public/data/learning-score.json'
const names = ['flex', 'local', 'learning', 'constant']
const iso = (t) => new Date(t).toISOString().slice(0, 10)
const sum = (a, f) => a.reduce((n, x) => n + f(x), 0)

function published(issue, n) {
  const p = issue.map()
  assert.equal(p.length, n)
  let total = 0
  for (let i = 0; i < n; i++) {
    if (!(p[i] > 0)) throw Error('Invalid daily probability')
    total += p[i]
  }
  assert(Math.abs(total - 1) < 1e-6, 'Daily probabilities must sum to one')
  const hit = mask(p)
  return (i) => {
    assert.equal(p[i], issue.probability(i), 'Issued map disagrees with event probability')
    return { hit: hit[i], log: Math.log(p[i]) }
  }
}

// Keep one score per event, including repetitions in the same issue and cell.
// Only the sensitivity sample drops later events in the same cell and month.
export function recorder(cells, ten) {
  const seen = new Set(),
    rows = []
  function score(f) {
    assert.equal(f.events.length, f.cells.length)
    const maps = Object.fromEntries(names.map((k) => [k, published(f.issue[k], cells.n)]))
    const issue = iso(f.time),
      month = issue.slice(0, 7)
    for (const [j, cell] of f.cells.entries()) {
      const { id, lat, lon, time } = f.events[j]
      assert(time >= f.time && time < f.time + day)
      assert.equal(cell, cells.index(lat, lon))
      const key = month + '/' + cell
      const scores = Object.fromEntries(names.map((k) => [k, maps[k](cell)]))
      rows.push({ issue, month, cell, id, lat, lon, first: !seen.has(key), ten: ten.has(id), scores })
      seen.add(key)
    }
  }
  return { score, rows }
}

function summarize(list) {
  assert(list.length > 0)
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

// Pair whole calendar months, matching the archived learner's descriptive
// ranges. Each resampled event carries its scores from both methods.
function paired(list, key) {
  const d = (r) => r.scores.flex.hit - r.scores[key].hit
  const map = new Map()
  for (const r of list) {
    if (!map.has(r.month)) map.set(r.month, { n: 0, hit: 0, log: 0 })
    const b = map.get(r.month)
    b.n++
    b.hit += d(r)
    b.log += r.scores.flex.log - r.scores[key].log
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

// Within one daily cell every report receives the same probability. Show
// both extremes by total log change and the largest gain and loss of hits.
function examples(rows, key) {
  const groups = new Map()
  for (const { issue, cell, id, lat, lon, scores } of rows) {
    const k = issue + '/' + cell
    if (!groups.has(k)) groups.set(k, { issue, cell, id, lat, lon, events: 0, hits: 0, logSum: 0 })
    const g = groups.get(k)
    g.events++
    g.hits += scores.flex.hit - scores[key].hit
    g.logSum += scores.flex.log - scores[key].log
  }
  const a = [...groups.values()].sort((x, y) => y.logSum - x.logSum)
  const byHits = a.toSorted((x, y) => y.hits - x.hits)
  return {
    gained: byHits[0].hits > 0 ? byHits[0] : null,
    lost: byHits.at(-1).hits < 0 ? byHits.at(-1) : null,
    logGain: a[0].logSum > 0 ? a[0] : null,
    logLoss: a.at(-1).logSum < 0 ? a.at(-1) : null,
  }
}

export function study(list) {
  return {
    all: summarize(list),
    first: summarize(list.filter((r) => r.first)),
    withoutTen: summarize(list.filter((r) => !r.ten)),
    comparisons: Object.fromEntries(names.slice(1).map((k) => [k, paired(list, k)])),
    examples: Object.fromEntries(['local', 'learning'].map((k) => [k, examples(list, k)])),
  }
}

export function verifyControls(out, archived) {
  function match(a, b) {
    assert.equal(a.events, b.events)
    for (const k of ['learning', 'constant']) {
      assert.equal(a[k].hits, b[k].hits, k + ' hits changed')
      assert(Math.abs(a[k].log - b[k].log) < 1e-10, k + ' log score changed')
    }
  }
  for (const k of ['history', 'firstIssue', 'endExclusive', 'selected']) assert.equal(out[k], archived[k])
  for (const p of ['replay', 'extension'])
    for (const s of ['all', 'first', 'withoutTen']) match(out[p][s], archived[p][s])
  for (const [year, scores] of Object.entries(archived.years)) match(out.years[year], scores)
  assert.equal(out.months.length, archived.months.length)
  for (const [i, m] of archived.months.entries()) {
    assert.equal(out.months[i].issue, m.issue)
    match(out.months[i].scores, m.scores)
  }
}

async function run() {
  const { evolvingReplay } = await import('../src/deform.ts')
  const archived = JSON.parse(read(reference))
  const inputs = [
    'data/catalog.csv',
    'data/confirm-2026.csv',
    'public/data/stable.bin',
    'public/data/direct-volume.json',
  ]
  const inputsSha256 = digests([...inputs, reference])
  for (const path of inputs) assert.equal(inputsSha256[path], archived.inputsSha256[path], path)
  const modules = readdirSync(new URL('src/', folder))
    .filter((f) => /^deform.*\.ts$/.test(f) && !/worker|panel|ui/.test(f))
    .sort()
    .map((f) => 'src/' + f)
  const codeSha256 = digests([...Object.keys(archived.codeSha256), ...modules, 'scripts/score-deform.mjs'])
  for (const [path, expected] of Object.entries(archived.codeSha256))
    assert.equal(codeSha256[path], expected, path)
  const cells = new Cells(240)
  const raw = read('public/data/stable.bin')
  const block = (j) =>
    Float32Array.from({ length: cells.n }, (_, i) => raw.readFloatLE((j * cells.n + i) * 4))
  const seeds = { stable: block(0), muted: block(3) }
  const fit = JSON.parse(read('public/data/direct-volume.json'))
  const csvs = inputs.slice(0, 2).map((path) => read(path).toString())
  // Reported depth enters only this retrospective sensitivity check.
  const ten = new Set(
    csvs.flatMap((csv) =>
      csv
        .trim()
        .split(/\r?\n/)
        .slice(1)
        .filter((line) => +line.split(',', 6)[4] === 10)
        .map((line) => line.split(',')[0]),
    ),
  )
  const archive = csvs
    .flatMap((csv) => reports(csv))
    .map(({ time, id, lat, lon, mag }) => ({ time: Math.round(time * day), id, lat, lon, mag }))
  const history = archive.filter((e) => e.time < firstIssue)
  const observations = archive.filter((e) => e.time >= firstIssue)
  const { score, rows } = recorder(cells, ten)
  const learned = evolvingReplay(cells, seeds, fit, history, observations, endOfArchive, score)
  const latest = learned.frame(endOfArchive)
  assert.equal(latest.events.length, 0)
  for (const name of names) published(latest.issue[name], cells.n)
  assert.equal(rows.length, observations.length)
  assert.equal(new Set(rows.map((r) => r.id)).size, rows.length)
  const out = {
    inputsSha256,
    codeSha256,
    firstIssue: iso(firstIssue),
    endExclusive: iso(endOfArchive),
    history: history.length,
    selected: Math.ceil(0.05 * cells.n),
    replay: study(rows.filter((r) => r.month < '2026')),
    extension: study(rows.filter((r) => r.month >= '2026')),
    years: Object.fromEntries(
      [2024, 2025, 2026].map((y) => [y, summarize(rows.filter((r) => r.month.startsWith(y)))]),
    ),
    months: [...Map.groupBy(rows, (r) => r.month).values()].map((list) => ({
      issue: list[0].issue,
      scores: summarize(list),
    })),
  }
  verifyControls(out, archived)
  const body = JSON.stringify(out, null, 2) + '\n'
  if (process.argv[2] === '--check') assert.equal(hash(read(file)), hash(body), 'Deforming replay changed')
  else writeFileSync(new URL(file, folder), body)
  for (const p of ['replay', 'extension']) console.log(p, out[p].all)
}

if (import.meta.main) await run()
