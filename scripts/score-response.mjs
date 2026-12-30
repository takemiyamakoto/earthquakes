// Exploratory daily replay on 2024–25 only. Earlier models share one
// chronological pass. The static references use a different horizon.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { evolvingReplay } from '../src/deform.ts'
import { day, reports } from '../src/feed.ts'
import { Activity, firstIssue, initial, mask } from '../src/learning.ts'
import { spatialKernel } from '../src/learning-geometry.ts'
import { checkResponse } from './response-lock.mjs'
import { Cells } from '../src/outlook.ts'

const url = (path) => new URL('../' + path, import.meta.url)
const read = (path) => readFileSync(url(path))
const json = (path) => JSON.parse(read(path))
const sha = (value) => createHash('sha256').update(value).digest('hex')
const file = 'public/data/response-score.json'
const end = Date.UTC(2025, 11, 31) + day
const iso = (t) => new Date(t).toISOString().slice(0, 10)
const models = ['response', 'isotropic', 'frozen', 'plain']
const earlier = ['flex', 'local', 'learning', 'constant', 'radial', 'muted']
const names = [...models, 'combinedDaily', ...earlier]
const controls = names.slice(1)
const record = (keys, value) => Object.fromEntries(keys.map((k) => [k, value(k)]))
const digests = (paths) => record(paths, (p) => sha(read(p)))
const sum = (list, value) => list.reduce((n, r) => n + value(r), 0)
const studies = ['directional', 'transfer', 'transport', 'partition']
const report = (name) => 'research/' + name + '/results/score.json'

function rank(map, i) {
  let r = 1
  for (let j = 0; j < map.length; j++) if (map[j] > map[i] || (map[j] === map[i] && j < i)) r++
  return r
}

// Save one event per contrast and direction, with the largest signed
// log-probability change among the eligible events. Ties keep the first.
export function recorder(n, ten) {
  const seen = new Set(),
    rows = []
  const examples = record(controls, () => ({ gained: null, lost: null, logGain: null, logLoss: null }))
  function score({ time, events, cells }, maps) {
    assert(time >= firstIssue && time < end && time % day === 0, 'Outside replay')
    assert.equal(events.length, cells.length)
    const areas = record(names, (k) => {
      const map = maps[k]
      assert(map instanceof Float64Array && map.length === n, 'Wrong map size or precision')
      let mass = 0
      for (let i = 0; i < n; i++) {
        if (!(map[i] > 0)) throw Error('Invalid cell probability')
        mass += map[i]
      }
      assert(Math.abs(mass - 1) < 1e-6, 'Daily map must sum to one')
      return mask(map)
    })
    const issue = iso(time),
      month = issue.slice(0, 7)
    for (const [j, e] of events.entries()) {
      assert(e.time >= time && e.time < time + day, 'Event outside issue')
      const cell = cells[j],
        key = month + '/' + cell
      assert(Number.isInteger(cell) && cell >= 0 && cell < n)
      const hit = record(names, (k) => areas[k][cell])
      const log = record(names, (k) => Math.log(maps[k][cell]))
      rows.push({ month, first: !seen.has(key), ten: ten.has(e.id), hit, log })
      seen.add(key)
      const ranks = {}
      const at = (k) => (ranks[k] ??= rank(maps[k], cell))
      for (const k of controls) {
        const logRatio = log.response - log[k]
        const save = (label, sign) => {
          const old = examples[k][label]
          if (old && sign * old.logRatio >= sign * logRatio) return
          examples[k][label] = {
            issue,
            id: e.id,
            lat: e.lat,
            lon: e.lon,
            mag: e.mag,
            cell,
            rank: at('response'),
            otherRank: at(k),
            logRatio,
          }
        }
        if (hit.response !== hit[k]) save(hit.response ? 'gained' : 'lost', hit.response ? 1 : -1)
        if (logRatio !== 0) save(logRatio > 0 ? 'logGain' : 'logLoss', Math.sign(logRatio))
      }
    }
  }
  return { score, rows, examples }
}

function summarize(list) {
  assert(list.length)
  return {
    events: list.length,
    ...record(names, (k) => ({
      hits: sum(list, (r) => r.hit[k]),
      log: sum(list, (r) => r.log[k]) / list.length,
    })),
  }
}

// Same 2,000 paired calendar-month draws as score-deform.mjs. Keep
// both outcomes for every reported event and weight months by count.
function compare(rows, bins, k) {
  const d = (r) => r.hit.response - r.hit[k]
  const blocks = bins.map((a) => [a.length, sum(a, d), sum(a, (r) => r.log.response - r.log[k])])
  let seed = 1241
  const hit = [],
    log = []
  for (let j = 0; j < 2000; j++) {
    let n = 0,
      h = 0,
      l = 0
    for (let m = 0; m < blocks.length; m++) {
      seed = (Math.imul(1664525, seed) + 1013904223) >>> 0
      const a = blocks[Math.floor((seed / 2 ** 32) * blocks.length)]
      n += a[0]
      h += a[1]
      l += a[2]
    }
    hit.push(h / n)
    log.push(l / n)
  }
  const interval = (a) => {
    a.sort((x, y) => x - y)
    return [a[50], a[1949]]
  }
  return {
    gained: rows.filter((r) => d(r) > 0).length,
    lost: rows.filter((r) => d(r) < 0).length,
    hitRate: interval(hit),
    log: interval(log),
  }
}
export function study({ rows, examples }) {
  const bins = [...Map.groupBy(rows, (r) => r.month).values()]
  return {
    all: summarize(rows),
    first: summarize(rows.filter((r) => r.first)),
    withoutTen: summarize(rows.filter((r) => !r.ten)),
    comparisons: record(controls, (k) => compare(rows, bins, k)),
    examples,
  }
}

function wins(candidate, models) {
  const entries = Object.values(models)
  assert(entries.every((m) => Number.isInteger(m.hits) && m.hits >= 0 && Number.isFinite(m.log)))
  return {
    count: entries.length,
    hitWins: entries.filter((m) => candidate.hits > m.hits).length,
    logWins: entries.filter((m) => candidate.log > m.log).length,
    bothWins: entries.filter((m) => candidate.hits > m.hits && candidate.log > m.log).length,
    bestHits: Math.max(...entries.map((m) => m.hits)),
    bestLog: Math.max(...entries.map((m) => m.log)),
  }
}

// Keep named arms including diagnostics. Explicitly repeated reference
// labels are left out. Different arms can yield identical forecasts.
export function staticReport({ events, response }) {
  const old = json('public/data/stable-score.json').comparisons
  const models = { stable: { hits: old.starting.hits, log: old.starting.logScore } }
  const shuffles = {}
  for (const [name, s] of Object.entries(old)) {
    assert(s.events === events && s.selected === 3667 && s.area === 0.05)
    const group = /^(conditionalShuffle|shuffle)\d+$/.test(name) ? shuffles : models
    group[name] = { hits: s.historyHits, log: s.historyLogScore }
  }
  for (const t of studies) {
    const { areas, pooled, selected } = json(report(t)).static
    const j = areas.indexOf(0.05)
    assert(pooled.events === events && selected[j] === 3667)
    for (const [key, m] of Object.entries(pooled.models)) {
      if (/^(prior|directional|transfer)(History|Fixed)$/.test(key)) continue
      if ((t === 'directional' || t === 'transfer') && ['real', 'history', 'fixed', 'summary'].includes(key))
        continue
      const group = /^shuffle\d+$/.test(key) ? shuffles : models
      group[t + '.' + key] = { hits: m.hits[j], log: m.meanLog }
    }
  }
  return {
    note: 'Descriptive comparison only. Static maps were fixed for two years. Daily maps can use newer reports. Counts are named arms, which may share forecasts.',
    ...wins(response, models),
    models,
    shuffles: wins(response, shuffles),
  }
}

async function run() {
  checkResponse()
  const { responseReplays } = await import('../src/response.ts')
  const inputsSha256 = digests([
    'data/catalog.csv',
    'public/data/discovery-volume.json',
    'public/data/response-model.json',
    'public/data/response-lock.json',
    'public/data/direct-volume.json',
    'public/data/frontier.bin',
    'public/data/stable.bin',
    'public/data/fixed-losses.json',
    'public/data/stable-score.json',
    ...studies.map(report),
  ])
  const codeSha256 = digests([
    'src/response.ts',
    'src/response-geometry.ts',
    'src/deform.ts',
    'src/feed.ts',
    'src/learning.ts',
    'src/learning-geometry.ts',
    'src/learning-data.ts',
    'src/outlook.ts',
    'src/catalog.ts',
    'src/patches.ts',
    'scripts/score-response.mjs',
  ])
  const prior = json('public/data/fixed-losses.json')
  for (const [path, hash] of Object.entries({ ...codeSha256, ...inputsSha256 }))
    if (prior.sha256[path]) assert.equal(hash, prior.sha256[path], path)
  assert.equal(
    inputsSha256['public/data/frontier.bin'],
    json('public/data/stable-score.json').priorSha256['public/data/frontier.bin'],
  )
  const cells = new Cells(240)
  const block = (name, j) => {
    const raw = read('public/data/' + name + '.bin')
    return Float32Array.from({ length: cells.n }, (_, i) => raw.readFloatLE(4 * (j * cells.n + i)))
  }
  const csv = read('data/catalog.csv').toString()
  // Reported depth enters evaluation only for the exact-10 km sensitivity.
  const ten = new Set(
    csv
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .filter((line) => +line.split(',', 6)[4] === 10)
      .map((line) => line.split(',')[0]),
  )
  const archive = reports(csv).map(({ id, time, mag, lat, lon }) => ({
    id,
    time: Math.round(time * day),
    mag,
    lat,
    lon,
  }))
  const history = archive.filter((e) => e.time < firstIssue),
    events = archive.filter((e) => e.time >= firstIssue)
  assert.equal(events.length, 6382)
  assert(events.every((e) => e.time < end))
  const combined = block('frontier', 3),
    base = Float64Array.from(combined)
  const fit = json('public/data/discovery-volume.json'),
    model = json('public/data/response-model.json')
  const forecasts = record(models, responseReplays(cells, base, fit, history, events, end, model))
  const direct = json('public/data/direct-volume.json')
  const matched = new Activity(
    cells,
    { stable: combined, muted: combined },
    history,
    spatialKernel(cells, direct),
  )
  const scratch = Array.from({ length: 4 }, () => new Float64Array(cells.n))
  const results = recorder(cells.n, ten)
  const seeds = { stable: block('stable', 0), muted: block('stable', 3) }
  evolvingReplay(cells, seeds, direct, history, events, end, (f) => {
    results.score(f, {
      ...record(models, (k) => forecasts[k].map(f.time)),
      combinedDaily: matched.fields(f.time, scratch)('constant', initial()).map(),
      ...record(earlier, (k) => f.issue[k].map()),
    })
    for (const e of f.events) matched.add(e)
  })
  const replay = study(results)
  assert.equal(replay.all.events, events.length)
  for (const k of earlier) {
    assert.equal(replay.all[k].hits, prior.tally[k].hits, k)
    assert(Math.abs(replay.all[k].log - prior.tally[k].log) < 1e-10, k)
  }
  const years = record(['2024', '2025'], (y) => summarize(results.rows.filter((r) => r.month.startsWith(y))))
  const out = {
    inputsSha256,
    codeSha256,
    firstIssue: iso(firstIssue),
    endExclusive: iso(end),
    history: history.length,
    selected: prior.selected,
    replay,
    years,
    static: staticReport(replay.all),
  }
  const body = JSON.stringify(out, null, 2) + '\n'
  if (process.argv[2] === '--check') assert.equal(sha(read(file)), sha(body), 'Response replay changed')
  else writeFileSync(url(file), body)
  console.log(replay.all)
}
if (import.meta.main) await run()
