// Descriptive supplement only. Score the first event per cell per calendar
// month against maps issued once before 2024, with no daily exclusions.
// Some named arms have the same map. The active-sequence tasks and random
// shuffles are separate experiments and are omitted.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { day, reports } from '../src/feed.ts'
import { mask } from '../src/learning.ts'
import { Cells } from '../src/outlook.ts'

const responseHash = '9229a92bf552b8faafb7f7a390ce795c6b79b6e086080fe9b1e5a6d2d07908df'
const boundaryHash = '148fa68bd60c785c002291556d4e6e83cb466686573d25a19453d1109b4e9565'
const cells = new Cells(240)
const width = cells.n * 4
const area = 0.05
const selected = Math.ceil(area * cells.n)
const primary = ['real', 'history', 'fixed', 'summary']

function read(path, expected) {
  const bytes = readFileSync(new URL('../' + path, import.meta.url))
  assert.equal(createHash('sha256').update(bytes).digest('hex'), expected, path)
  return bytes
}

function check(actual, target, label) {
  assert.equal(actual.hits, target.hits, label)
  assert(Math.abs(actual.log - target.log) < 1e-10, label)
}

// A primary map exists on disk. Recompute its raw selection once and score
// both samples on exactly that same selection, including all empty cells.
function replay(bytes, rows, first, fullExpected, firstExpected, label) {
  assert.equal(bytes.length, width)
  const p = Float64Array.from({ length: cells.n }, (_, i) => bytes.readFloatLE(4 * i))
  assert(p.every((x) => x > 0 && Number.isFinite(x)))
  assert(Math.abs(p.reduce((s, x) => s + x, 0) - 1) < 1e-6)
  const hit = mask(p)
  function score(events) {
    return {
      hits: events.reduce((s, e) => s + hit[e.cell], 0),
      log: events.reduce((s, e) => s + Math.log(p[e.cell]), 0) / events.length,
    }
  }
  const result = score(first)
  check(score(rows), fullExpected, label)
  check(result, firstExpected, label)
  return result
}

// Stable stores the digest of (Stable bytes, control bytes) for each
// pair. Use that as the identifier even when several arms have equal scores.
function stableArms(archive, rows, first, result) {
  const source = 'public/data/stable-score.json'
  const stable = JSON.parse(read(source, archive.inputsSha256[source]))
  const raw = read('public/data/stable.bin', stable.mapsSha256)
  const base = raw.subarray(0, width)
  const maps = new Map()
  function index(bytes) {
    assert.equal(bytes.length % width, 0)
    for (let i = 0; i < bytes.length; i += width) {
      const block = bytes.subarray(i, i + width)
      const digest = createHash('sha256').update(base).update(block).digest('hex')
      maps.set(digest, block)
    }
  }
  index(raw)
  for (const [path, digest] of Object.entries(stable.priorSha256))
    if (path.endsWith('.bin')) index(read(path, digest))
  const ref = stable.comparisons.starting.firstPerMonth
  const baseline = { hits: ref.hits, log: ref.logScore }
  result.stable = replay(base, rows, first, archive.static.models.stable, baseline, 'stable')
  for (const [label, s] of Object.entries(stable.comparisons)) {
    if (/^(conditionalShuffle|shuffle)\d+$/.test(label)) continue
    assert.equal(s.catalogSha256, stable.catalogSha256)
    assert.equal(s.events, rows.length)
    assert.equal(s.firstPerMonth.events, first.length)
    assert.equal(s.selected, selected)
    assert.equal(s.area, area)
    const full = { hits: s.historyHits, log: s.historyLogScore }
    const subset = { hits: s.firstPerMonth.historyHits, log: s.firstPerMonth.historyLogScore }
    check(full, archive.static.models[label], label)
    check({ hits: s.firstPerMonth.hits, log: s.firstPerMonth.logScore }, baseline, label)
    const bytes = maps.get(s.mapSha256)
    assert(bytes, 'Could not recover ' + label)
    result[label] = replay(bytes, rows, first, full, subset, label)
  }
}

// Additional ablations were saved as scores only. Their raw first-month
// numbers come from the pinned reports. Check their overall sample, yearly
// breakdown and 5% column before including them alongside the retained maps.
function studyArms(archive, rows, first, result, study) {
  const root = 'research/' + study + '/results/'
  const path = root + 'score.json'
  const score = JSON.parse(read(path, study === 'boundary' ? boundaryHash : archive.inputsSha256[path]))
  const freeze = JSON.parse(readFileSync(new URL('../' + root + 'freeze.json', import.meta.url)))
  assert.equal(freeze.catalogSha256, archive.inputsSha256['data/catalog.csv'])
  const maps = read(root + 'maps.bin', freeze.mapsSha256)
  assert.equal(maps.length, primary.length * width)
  const earlier = study === 'directional' || study === 'transfer'
  function add(s, variant = '') {
    assert.equal(s.pooled.events, rows.length)
    assert.equal(s.firstPerMonth.events, first.length)
    const j = s.areas.indexOf(area)
    assert.equal(s.selected[j], selected)
    for (const [k, model] of Object.entries(s.firstPerMonth.models)) {
      if (/^(prior|directional|transfer)(History|Fixed)$/.test(k) || /^shuffle\d+$/.test(k)) continue
      const label = [study, variant, k].filter(Boolean).join('.')
      const full = { hits: s.pooled.models[k].hits[j], log: s.pooled.models[k].meanLog }
      const subset = { hits: model.hits[j], log: model.meanLog }
      assert(Number.isInteger(subset.hits) && subset.hits >= 0 && subset.hits <= first.length)
      assert(Number.isFinite(subset.log) && subset.log < 0)
      const years = Object.values(s.years)
      assert.equal(years.reduce((n, y) => n + y.events, 0), rows.length)
      check({
        hits: years.reduce((n, y) => n + y.models[k].hits[j], 0),
        log: years.reduce((n, y) => n + y.models[k].meanLog * y.events, 0) / rows.length,
      }, full, label)
      const i = primary.indexOf(k)
      if (!variant && i >= 0) {
        const bytes = maps.subarray(i * width, (i + 1) * width)
        const direct = replay(bytes, rows, first, full, subset, label)
        if (earlier) {
          const alias = study + ['', 'History', 'Fixed', 'Summary'][i]
          check(direct, result[alias], label)
          continue
        }
        result[label] = direct
      } else result[label] = subset
      if (study !== 'boundary') check(full, archive.static.models[label], label)
    }
  }
  add(score.static)
  if (study === 'boundary')
    for (const [name, variant] of Object.entries(score.variants))
      if (variant.static) add(variant.static, name)
}

export function staticFirst(rows) {
  const archive = JSON.parse(read('public/data/response-score.json', responseHash))
  const csv = read('data/catalog.csv', archive.inputsSha256['data/catalog.csv'])
  const events = reports(csv.toString())
    .map((e) => ({ ...e, time: Math.round(e.time * day) }))
    .filter((e) => e.time >= Date.UTC(2024, 0) && e.time < Date.UTC(2026, 0))
    .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  assert.equal(rows.length, archive.replay.all.events)
  assert.equal(rows.length, events.length)
  const seen = new Set()
  for (const [i, r] of rows.entries()) {
    const e = events[i]
    assert.equal(r.id, e.id)
    assert.equal(r.time, e.time)
    assert.equal(r.cell, cells.index(e.lat, e.lon))
    const key = new Date(r.time).toISOString().slice(0, 7) + '/' + r.cell
    assert.equal(r.first, !seen.has(key))
    seen.add(key)
  }
  const first = rows.filter((r) => r.first)
  assert.equal(first.length, archive.replay.first.events)
  const result = {}
  stableArms(archive, rows, first, result)
  for (const study of ['directional', 'transfer', 'transport', 'partition'])
    studyArms(archive, rows, first, result, study)
  assert.deepEqual(Object.keys(result).sort(), Object.keys(archive.static.models).sort())
  studyArms(archive, rows, first, result, 'boundary')
  return result
}

if (import.meta.main) {
  const { controls } = await import('./novel-controls.mjs')
  console.log(JSON.stringify(staticFirst(controls()), null, 2))
}
