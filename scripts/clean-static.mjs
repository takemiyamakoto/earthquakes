// Compare only archived, unshuffled maps with recoverable probabilities.
// The 48 diagnostic rows published as aggregate scores in novel-static
// cannot be intersected with the 10 km exclusion. Some maps have aliases.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { day } from '../src/feed.ts'
import { mask } from '../src/learning.ts'
import { Cells } from '../src/outlook.ts'
import { priorCells } from './novel-controls.mjs'

const grid = new Cells(240)
const width = 4 * grid.n
const novelHash = '5a4a804470899149a2088410c9ed4f839aa72d63ec5d9f2cefb7d225fc28f955'
const stableHash = 'd6e7f05de77fe2c74005dae0a6b876a66095763b65316d56231e3765d30a0d30'
const studies = {
  transport: '3bdbddf6f5f13714d31f1afc5f48c093f144038071bb66088b156705f1c4189d',
  partition: 'c5a450c477b390cdb3f93aa9790d7afd414865d896f45563bde1237f7beaff94',
  boundary: 'c5a450c477b390cdb3f93aa9790d7afd414865d896f45563bde1237f7beaff94',
}

function read(path, digest) {
  const bytes = readFileSync(new URL('../' + path, import.meta.url))
  assert.equal(createHash('sha256').update(bytes).digest('hex'), digest, path)
  return bytes
}

// Verify the sample before opening any maps. A first report at 10 km
// still occupies its cell, even though it is excluded from scoring.
function sample(rows, archive) {
  assert.equal(rows.length, archive.all.scores.events)
  const catalog = read('data/catalog.csv', archive.hashes['data/catalog.csv']).toString()
  const events = catalog
    .trim()
    .split(/\r?\n/)
    .slice(1)
    .map((row) => row.split(',', 5))
    .filter(([, date]) => date >= '2024-01-01' && date < '2026-01-01')
    .sort(([a, t], [b, u]) => Date.parse(t) - Date.parse(u) || (a < b ? -1 : 1))
  assert.equal(events.length, rows.length)
  const seen = new Set()
  for (const [i, [id, date, lat, lon, depth]] of events.entries()) {
    const r = rows[i]
    assert.equal(r.id, id)
    assert.equal(r.time, Date.parse(date))
    assert.equal(r.cell, grid.index(+lat, +lon))
    const key = date.slice(0, 7) + '/' + r.cell
    assert.equal(r.first, !seen.has(key), 'Incorrect first-event flag for ' + id)
    assert.equal(r.ten, +depth === 10, 'Incorrect depth flag for ' + id)
    seen.add(key)
  }
  const first = rows.filter((r) => r.first)
  const clean = first.filter((r) => !r.ten)
  assert.equal(first.length, archive.first.scores.events)
  assert(clean.length > 0)
  return { first, clean }
}

// Stable identifies each archived control by the SHA-256 digest of the
// Stable map followed by that control. Never infer equality from scores.
function* blocks() {
  const stable = JSON.parse(read('public/data/stable-score.json', stableHash))
  const raw = read('public/data/stable.bin', stable.mapsSha256)
  const base = raw.subarray(0, width)
  yield ['stable', base]
  const maps = new Map()
  function index(bytes) {
    assert.equal(bytes.length % width, 0)
    for (let i = 0; i < bytes.length; i += width) {
      const block = bytes.subarray(i, i + width)
      maps.set(createHash('sha256').update(base).update(block).digest('hex'), block)
    }
  }
  index(raw)
  for (const [path, hash] of Object.entries(stable.priorSha256))
    if (path.endsWith('.bin')) index(read(path, hash))
  for (const [name, { mapSha256 }] of Object.entries(stable.comparisons)) {
    if (/^(conditionalShuffle|shuffle)\d+$/.test(name)) continue
    assert(maps.has(mapSha256), 'Missing static map for ' + name)
    yield [name, maps.get(mapSha256)]
  }
  for (const [study, hash] of Object.entries(studies)) {
    const bytes = read('research/' + study + '/results/maps.bin', hash)
    const names = ['real', 'history', 'fixed', 'summary']
    assert.equal(bytes.length, names.length * width)
    for (const [j, name] of names.entries())
      yield [study + '.' + name, bytes.subarray(j * width, (j + 1) * width)]
  }
}

// Excluding cells can only remove earlier ranks. Reuse one full ordering
// per map, including the lower-index tie break, across all daily issues.
function conditioned(p, days, selected, count) {
  const order = Uint32Array.from(p.keys()).sort((a, b) => p[b] - p[a] || a - b)
  const rank = new Uint32Array(p.length)
  for (let i = 0; i < order.length; i++) rank[order[i]] = i + 1
  const total = p.reduce((s, v) => s + v, 0)
  let hits = 0,
    log = 0
  for (const { blocked, targets } of days) {
    let mass = total
    for (const j of blocked) mass -= p[j]
    assert(mass > 0 && p.length - blocked.size >= selected)
    for (const { cell } of targets) {
      assert(!blocked.has(cell))
      let position = rank[cell]
      for (const j of blocked) if (rank[j] < rank[cell]) position--
      if (position <= selected) hits++
      log += Math.log(p[cell] / mass)
    }
  }
  return { hits, log: log / count }
}

export function staticEligible(rows) {
  const previous = priorCells()
  const days = []
  for (const [t, batch] of Map.groupBy(rows, (r) => Math.floor(r.time / day) * day)) {
    // All reports count toward occupancy on subsequent days, including
    // excluded depths and days with no qualifying targets.
    const blocked = previous(
      t,
      batch.map((r) => r.cell),
    )
    const targets = batch.filter((r) => r.first && !r.ten)
    if (targets.length) days.push({ blocked, targets })
  }
  return replay(rows, days)
}

export function staticClean(rows) {
  return replay(rows)
}

function replay(rows, days) {
  const archive = JSON.parse(read('public/data/novel-score.json', novelHash))
  const { first, clean } = sample(rows, archive)
  const results = {}
  for (const [name, bytes] of blocks()) {
    const p = Float64Array.from({ length: grid.n }, (_, i) => bytes.readFloatLE(4 * i))
    assert(p.every((x) => x > 0 && Number.isFinite(x)))
    assert(Math.abs(p.reduce((s, v) => s + v, 0) - 1) < 1e-6)
    const hit = mask(p)
    assert.equal(
      hit.reduce((s, v) => s + v, 0),
      archive.selected,
    )
    function score(events) {
      return {
        hits: events.reduce((s, e) => s + hit[e.cell], 0),
        log: events.reduce((s, e) => s + Math.log(p[e.cell]), 0) / events.length,
      }
    }
    assert.deepEqual(score(first), archive.staticFirst[name], name)
    results[name] = days ? conditioned(p, days, archive.selected, clean.length) : score(clean)
  }
  return results
}

if (import.meta.main) {
  const { controls } = await import('./novel-controls.mjs')
  console.log(JSON.stringify(staticClean(controls()), null, 2))
}
