// Post-replay accounting. The two intermediate projections answer which
// part of Combined changed the score. No model is selected or refitted.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { parseCatalog } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'
import { attribute, project, ranked } from './combined-diagnosis.mjs'
import { evaluationRows } from './score-robust.mjs'

const file = (name) => new URL('../public/data/' + name, import.meta.url)
const read = (name, hash) => {
  const bytes = readFileSync(file(name))
  if (hash) assert.equal(createHash('sha256').update(bytes).digest('hex'), hash, name)
  return bytes
}
const grid = new Cells(240)
const k = Math.ceil(0.05 * grid.n)
const block = (bytes, j) =>
  Float32Array.from({ length: grid.n }, (_, i) => bytes.readFloatLE(4 * (j * grid.n + i)))

export function diagnoseResidual(model = 'residual') {
  assert(['residual', 'stable'].includes(model))
  const lock = JSON.parse(read(model + '-lock.json'))
  const report = JSON.parse(read(model + '-score.json'))
  for (const key of Object.keys(lock)) assert.deepEqual(lock[key], report[key], key)
  const reference = report.comparisons.starting
  const data = (name) => read(name, lock.priorSha256['public/data/' + name])
  const maps = read(model + '.bin', lock.mapsSha256)
  const effects = read(model + '-effects.bin', lock.effectsSha256)
  const stats = block(data('density.bin'), 4)
  const combined = ranked(block(data('frontier.bin'), 3))
  const final = ranked(block(maps, 0))
  const muted = ranked(block(maps, 3))
  const shift = block(effects, 0)
  const p = Float64Array.from(stats, (x, i) => x * Math.exp(shift[i]))
  const z = p.reduce((a, b) => a + b, 0)
  const corrected = p.map((x) => x / z)
  // Use the published selections exactly. Check both endpoints before
  // attributing their difference to rank and intensity in either order.
  assert.deepEqual(project(stats, combined.rank, k).p, combined.p)
  assert.deepEqual(project(corrected, final.rank, k).p, final.p)
  const mask = project(stats, final.rank, k)
  const rate = project(corrected, combined.rank, k)
  const catalog = read('../../data/catalog.csv', lock.catalogSha256)
  const events = parseCatalog(catalog.toString(), [])
    .filter((e) => e.time >= '2024' && e.time < '2026' && e.mag >= 4.8)
    .sort((a, b) => Date.parse(a.time) - Date.parse(b.time))
  const rows = evaluationRows(catalog, grid)
  assert.equal(rows.length, events.length)
  const hit = (a, i) => Number(a.rank[i] <= k)
  const changed = (i) => hit(final, i) - hit(combined, i)
  const disagreements = []
  for (const [j, r] of rows.entries()) {
    const i = r.cell
    const e = events[j]
    assert.equal(grid.index(e.lat, e.lon), i)
    assert.equal(Date.parse(e.time), r.time)
    if (changed(i))
      disagreements.push({
        id: e.id,
        cell: i,
        place: e.place,
        time: e.time,
        hits: changed(i),
        before: combined.rank[i],
        after: final.rank[i],
        muted: muted.rank[i],
      })
  }
  function summarize(rows) {
    const sum = (f) => rows.reduce((a, { cell }) => a + f(cell), 0)
    const comparison = (a, b) => sum((i) => Math.log(a.p[i] / b.p[i])) / rows.length
    const gain = comparison(final, combined)
    return {
      events: rows.length,
      hits: sum(changed),
      gain,
      ...attribute(gain, comparison(mask, combined), comparison(rate, combined)),
      geometryGain: comparison(final, muted),
      geometryHits: sum((i) => hit(final, i) - hit(muted, i)),
    }
  }
  const samples = {
    all: summarize(rows),
    first: summarize(rows.filter((r) => r.first)),
    repeats: summarize(rows.filter((r) => !r.first)),
    bothHit: summarize(rows.filter(({ cell: i }) => hit(final, i) && hit(combined, i))),
    changed: summarize(rows.filter(({ cell: i }) => changed(i))),
    bothMiss: summarize(rows.filter(({ cell: i }) => !hit(final, i) && !hit(combined, i))),
  }
  assert.equal(samples.all.events, reference.events)
  assert.equal(samples.all.hits, reference.hits - reference.historyHits)
  assert(Math.abs(samples.all.gain - reference.gain) < 1e-12)
  assert.equal(disagreements.length, reference.geometryOnly + reference.historyOnly)
  return {
    mapsSha256: lock.mapsSha256,
    swaps: final.rank.reduce((n, _, i) => n + Number(changed(i) > 0), 0),
    samples,
    disagreements,
  }
}

// These are post-hoc diagnostics, separate from the frozen leaderboard.
// Both endpoints must match the frozen maps in residual_validation.rs.
function inspectBlocks() {
  const lock = JSON.parse(read('residual-lock.json'))
  const rows = evaluationRows(read('../../data/catalog.csv', lock.catalogSha256), grid)
  const saved = read('residual.bin', lock.mapsSha256)
  const changed = read('../../.cache/footprint/residual-ablations.bin')
  assert.equal(changed.length, 8 * grid.n)
  const derived = {
    full: block(saved, 0),
    bothMuted: block(saved, 3),
    transportMuted: block(changed, 0),
    directTermsMuted: block(changed, 1),
  }
  const result = {}
  for (const [label, p] of Object.entries(derived)) {
    assert(p.every((x) => x > 0 && Number.isFinite(x)))
    assert(Math.abs(p.reduce((s, x) => s + x, 0) - 1) < 1e-6)
    const { rank } = ranked(p)
    let hits = 0,
      log = 0,
      first = 0,
      firstLog = 0,
      count = 0
    for (const { cell, first: initial } of rows) {
      const hit = Number(rank[cell] <= k)
      hits += hit
      log += Math.log(p[cell])
      if (initial) {
        first += hit
        firstLog += Math.log(p[cell])
        count++
      }
    }
    result[label] = { hits, log: log / rows.length, first, firstLog: firstLog / count }
  }
  const s = JSON.parse(read('residual-score.json')).comparisons.muted
  assert.equal(result.full.hits, s.hits)
  assert.equal(result.bothMuted.hits, s.historyHits)
  assert(Math.abs(result.full.log - result.bothMuted.log - s.gain) < 1e-10)
  console.table(result)
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const args = process.argv.slice(2)
  const model = args[0] === '--stable' ? 'stable' : 'residual'
  if (model === 'stable') args.shift()
  if (model === 'residual' && args.length === 1 && args[0] === '--blocks') {
    inspectBlocks()
  } else {
    if (args.length > 1 || (args.length && args[0] !== '--check'))
      throw Error('Usage: node scripts/residual-diagnosis.mjs [--stable] [--check] or --blocks')
    const name = model + '-diagnosis.json'
    const json = JSON.stringify(diagnoseResidual(model), null, 2) + '\n'
    if (args.length) assert.equal(read(name).toString(), json)
    else writeFileSync(file(name), json)
  }
}
