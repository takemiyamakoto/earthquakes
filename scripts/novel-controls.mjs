// Evaluation only. Preserve the old scorer's UTC ordering, daily support,
// exact-depth flags and first event per cell per calendar month.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { evolvingReplay } from '../src/deform.ts'
import { day, reports } from '../src/feed.ts'
import { Activity, firstIssue, initial, mask } from '../src/learning.ts'
import { spatialKernel } from '../src/learning-geometry.ts'
import { Cells } from '../src/outlook.ts'
import { responseReplays } from '../src/response.ts'
import { checkResponse } from './response-lock.mjs'
import { recorder, study } from './score-response.mjs'

const models = ['response', 'isotropic', 'frozen', 'plain']
const earlier = ['flex', 'local', 'learning', 'constant', 'radial', 'muted']
export const dailyNames = [...models, 'combinedDaily', ...earlier]
export const staticNames = ['starting', 'history', 'incremental', 'depthOnly', 'stable', 'stableMuted']
export const names = [...dailyNames, ...staticNames]
const network = 'research/footprint/network/network.bin'
const density = 'public/data/density.bin'
const record = (keys, f) => Object.fromEntries(keys.map((k) => [k, f(k)]))
const url = (p) => new URL('../' + p, import.meta.url)
const read = (p) => readFileSync(url(p))
const json = (p) => JSON.parse(read(p))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const scoreFile = 'public/data/response-score.json'
const file = '.cache/footprint/novel/controls.json'
const end = Date.UTC(2026, 0)
const cells = new Cells(240)

function inputs() {
  checkResponse()
  const saved = json(scoreFile)
  const hashes = { ...saved.inputsSha256, ...saved.codeSha256 }
  for (const [path, digest] of Object.entries(hashes)) assert.equal(sha(read(path)), digest, path)
  const prior = json('public/data/stable-score.json').priorSha256
  for (const path of [network, density]) assert.equal(sha(read(path)), prior[path], path)
  const sha256 = {
    [network]: prior[network],
    [density]: prior[density],
    ...hashes,
    ...record([scoreFile, 'scripts/response-lock.mjs', 'scripts/novel-controls.mjs'], (p) => sha(read(p))),
  }
  const csv = read('data/catalog.csv').toString()
  const ten = new Set(
    csv
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .filter((r) => +r.split(',', 6)[4] === 10)
      .map((r) => r.split(',')[0]),
  )
  const catalog = reports(csv).map(({ id, time, lat, lon, mag }) => ({
    id,
    time: Math.round(time * day),
    lat,
    lon,
    mag,
  }))
  const history = catalog.filter((e) => e.time < firstIssue)
  const events = catalog
    .filter((e) => e.time >= firstIssue)
    .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  assert.equal(history.length, saved.history)
  assert.equal(events.length, 6382)
  assert(events.every((e) => e.time < end))
  return { saved, sha256, ten, history, events }
}

// One complete batch per UTC issue. The old replay omits empty days, so
// a month can start here on a date other than the first.
export function priorCells() {
  let month = ''
  let last = -Infinity
  const occupied = new Set()
  return (time, batch) => {
    assert(Number.isSafeInteger(time) && time % day === 0 && time > last)
    last = time
    const current = new Date(time).toISOString().slice(0, 7)
    if (month !== current) occupied.clear()
    month = current
    const before = new Set(occupied)
    for (const i of batch) occupied.add(i)
    return before
  }
}

// Exclude only cells reported on earlier UTC dates this month. Keep the
// original number of selections and the original cell-index tie break.
// The mask is invariant to division by the total eligible probability.
export function eligible(p, blocked) {
  const q = p.slice()
  for (const i of blocked) {
    assert(Number.isInteger(i) && i >= 0 && i < q.length)
    q[i] = 0
  }
  let mass = 0
  for (let i = 0; i < q.length; i++) {
    if (!(p[i] > 0)) throw Error('Invalid control probability')
    mass += q[i]
  }
  assert(Number.isFinite(mass) && mass > 0 && q.length - blocked.size >= Math.ceil(q.length * 0.05))
  const selected = mask(q)
  for (const i of blocked) assert.equal(selected[i], 0)
  return { selected, mass }
}

function replay({ history, events, ten, saved, sha256 }) {
  const block = (path, j) => {
    const bytes = read(path)
    return Float32Array.from({ length: cells.n }, (_, i) => bytes.readFloatLE((j * cells.n + i) * 4))
  }
  const combined = block('public/data/frontier.bin', 3)
  const forecasts = record(
    models,
    responseReplays(
      cells,
      Float64Array.from(combined),
      json('public/data/discovery-volume.json'),
      history,
      events,
      end,
      json('public/data/response-model.json'),
    ),
  )
  const direct = json('public/data/direct-volume.json')
  const matched = new Activity(
    cells,
    { stable: combined, muted: combined },
    history,
    spatialKernel(cells, direct),
  )
  const scratch = Array.from({ length: 4 }, () => new Float64Array(cells.n))
  const seeds = { stable: block('public/data/stable.bin', 0), muted: block('public/data/stable.bin', 3) }
  const fixed = {
    starting: Float64Array.from(combined),
    history: Float64Array.from(block(density, 3)),
    incremental: Float64Array.from(block(network, 4)),
    depthOnly: Float64Array.from(block(density, 4)),
    stable: Float64Array.from(seeds.stable),
    stableMuted: Float64Array.from(seeds.muted),
  }
  const rawArea = record(staticNames, (k) => {
    const p = fixed[k]
    assert(p.every((x) => Number.isFinite(x) && x > 0))
    assert(Math.abs(p.reduce((a, b) => a + b, 0) - 1) < 1e-6)
    return mask(p)
  })
  const old = recorder(cells.n, ten)
  const rows = []
  const before = priorCells()
  evolvingReplay(cells, seeds, direct, history, events, end, (f) => {
    const blocked = before(f.time, f.cells)
    const maps = {
      ...record(models, (k) => forecasts[k].map(f.time)),
      combinedDaily: matched.fields(f.time, scratch)('constant', initial()).map(),
      ...record(earlier, (k) => f.issue[k].map()),
      ...fixed,
    }
    old.score(f, maps)
    // The eligibility filter is fixed through this entire day, even if
    // several reports are recorded in the same cell on its first day.
    const firstMaps = f.cells.some((i) => !blocked.has(i))
      ? record(names, (k) => eligible(maps[k], blocked))
      : null
    for (const [j, e] of f.events.entries()) {
      const { first, ten, hit, log } = old.rows[rows.length]
      const cell = f.cells[j]
      const row = {
        ...e,
        cell,
        first,
        ten,
        hit: { ...hit, ...record(staticNames, (k) => rawArea[k][cell]) },
        log: { ...log, ...record(staticNames, (k) => Math.log(fixed[k][cell])) },
      }
      if (first) {
        assert(!blocked.has(cell))
        row.hitFirst = record(names, (k) => firstMaps[k].selected[cell])
        row.logFirst = record(names, (k) => Math.log(maps[k][cell] / firstMaps[k].mass))
      }
      rows.push(row)
      matched.add(e)
    }
  })
  assert.deepEqual(study(old), saved.replay, 'Old control replay changed')
  return { sha256, rowsSha256: sha(JSON.stringify(rows)), rows }
}

// A cached result is usable only for the exact inputs that generated it.
// Verify its event order, labels and official totals again on every read.
function verify(cache, { sha256, events, ten, saved }) {
  assert.deepEqual(cache.sha256, sha256, 'Stale control cache. Run node scripts/novel-controls.mjs')
  const { rows } = cache
  assert.equal(sha(JSON.stringify(rows)), cache.rowsSha256, 'Damaged control cache')
  assert.equal(rows.length, events.length)
  const seen = new Set()
  for (const [i, r] of rows.entries()) {
    const { cell, first, ten: exact, hit, log, hitFirst, logFirst, ...event } = r
    assert.deepEqual(event, events[i])
    assert.equal(cell, cells.index(r.lat, r.lon))
    assert.equal(exact, ten.has(r.id))
    const key = new Date(r.time).toISOString().slice(0, 7) + '/' + cell
    assert.equal(first, !seen.has(key))
    seen.add(key)
    assert.deepEqual(Object.keys(hit), names)
    assert.deepEqual(Object.keys(log), names)
    if (first) {
      assert.deepEqual(Object.keys(hitFirst), names)
      assert.deepEqual(Object.keys(logFirst), names)
    } else {
      assert.equal(hitFirst, undefined)
      assert.equal(logFirst, undefined)
    }
    for (const k of names) {
      assert(hit[k] === 0 || hit[k] === 1)
      assert(Number.isFinite(log[k]) && log[k] < 0)
      if (first) {
        assert(hitFirst[k] === 0 || hitFirst[k] === 1)
        assert(hitFirst[k] >= hit[k])
        assert(Number.isFinite(logFirst[k]) && logFirst[k] < 0 && logFirst[k] >= log[k] - 1e-6)
      }
    }
  }
  function totals(sample, target) {
    assert.equal(sample.length, target.events)
    for (const k of dailyNames) {
      assert.equal(sample.reduce((s, r) => s + r.hit[k], 0), target[k].hits, k)
      assert.equal(sample.reduce((s, r) => s + r.log[k], 0) / sample.length, target[k].log, k)
    }
  }
  for (const k of staticNames) {
    const expected = saved.static.models[k === 'stableMuted' ? 'muted' : k]
    assert.equal(rows.reduce((s, r) => s + r.hit[k], 0), expected.hits, k)
    assert(Math.abs(rows.reduce((s, r) => s + r.log[k], 0) / rows.length - expected.log) < 1e-10, k)
  }
  totals(rows, saved.replay.all)
  totals(rows.filter((r) => r.first), saved.replay.first)
  totals(rows.filter((r) => !r.ten), saved.replay.withoutTen)
  for (const year of [2024, 2025])
    totals(rows.filter((r) => new Date(r.time).getUTCFullYear() === year), saved.years[year])
  return rows
}

export function controls() {
  return verify(json(file), inputs())
}

if (import.meta.main) {
  const check = process.argv[2] === '--check'
  assert(process.argv.length === 2 || (check && process.argv.length === 3))
  const source = inputs()
  if (check) verify(json(file), source)
  const cache = replay(source)
  verify(cache, inputs())
  if (check) assert.equal(json(file).rowsSha256, cache.rowsSha256, 'Control rows changed')
  else {
    mkdirSync(new URL('.', url(file)), { recursive: true })
    const tmp = file + '.' + process.pid + '.tmp'
    writeFileSync(url(tmp), JSON.stringify(cache) + '\n')
    renameSync(url(tmp), url(file))
  }
  const rows = controls()
  console.log({
    models: names.length,
    events: rows.length,
    first: rows.filter((r) => r.first).length,
    withoutTen: rows.filter((r) => !r.ten).length,
    rowsSha256: cache.rowsSha256,
  })
}
