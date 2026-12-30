// Earlier, non-overlapping two-year issues only. All recorded SHA-256 keys
// are relative to .cache/footprint, independent of the local build directory.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { existsSync, readFileSync } from 'node:fs'
import { day, reports } from '../src/feed.ts'
import { mask } from '../src/learning.ts'
import { Cells } from '../src/outlook.ts'
import { geodetic } from '../src/patches.ts'

const cells = new Cells(240)
const root = new URL('../.cache/footprint/', import.meta.url)
const build = new URL('residual-run/.cache/footprint/', root)
const pinned = JSON.parse(
  readFileSync(new URL('../research/robust/design.json', import.meta.url)),
).trainingFiles
const sum = (a) => a.reduce((s, x) => s + x, 0)

// Mirror frontier/learn.rs::reconcile. Depth stats supplies probabilities.
// Incremental depth supplies the top 5% (Float32 ranking, cell ID breaks ties).
export function reconcile(stats, rank) {
  for (const p of [stats, rank]) {
    assert.equal(p.length, cells.n)
    assert(p.every((v) => Number.isFinite(v) && v > 0) && Math.abs(sum(p) - 1) < 1e-6)
  }
  const selected = mask(Float64Array.from(rank, Math.fround))
  const adjust = (i, b) => (selected[i] ? Math.max(stats[i], b * 1.000001) : Math.min(stats[i], b))
  let lo = 0,
    hi = stats.reduce((a, b) => Math.max(a, b), 0)
  for (let k = 0; k < 50; k++) {
    const b = (lo + hi) / 2
    let change = 0
    for (let i = 0; i < stats.length; i++) change += adjust(i, b) - stats[i]
    if (change > 0) hi = b
    else lo = b
  }
  const base = Float64Array.from(stats, (_, i) => adjust(i, hi))
  const total = sum(base)
  for (let i = 0; i < base.length; i++) base[i] /= total
  assert.deepEqual(mask(Float64Array.from(base, Math.fround)), selected)
  return base
}

let catalog
function archive(bytes) {
  // The archive digest is pinned. Return new event records for each replay.
  if (!catalog) {
    catalog = reports(bytes.toString()).map(({ id, time, lat, lon, mag }) => ({
      id,
      time: Math.round(time * day),
      lat,
      lon,
      mag,
    }))
    assert.equal(catalog.length, 97910)
    assert.equal(new Set(catalog.map((e) => e.id)).size, catalog.length)
    assert(
      catalog.every(
        (e) =>
          e.id &&
          e.mag >= 4.8 &&
          Math.abs(e.lat) <= 90 &&
          Math.abs(e.lon) <= 180 &&
          e.time >= Date.UTC(1990, 0) &&
          e.time < Date.UTC(2024, 0),
      ),
    )
  }
  return catalog
}

export function loadPrefix(year) {
  if (!Number.isInteger(year) || year % 2 || year < 2004 || year > 2022)
    throw new RangeError('Expected an even issue year from 2004 to 2022')
  const digests = {}
  function read(name) {
    const file = new URL(name, root)
    const bytes = readFileSync(existsSync(file) ? file : new URL(name, build))
    digests[name] = createHash('sha256').update(bytes).digest('hex')
    if (pinned[name]) assert.equal(digests[name], pinned[name], name)
    return bytes
  }
  const start = Date.UTC(year, 0),
    end = Date.UTC(year + 2, 0)
  const rows = archive(read('geometry.csv')).filter((e) => e.time >= start - 180 * day && e.time < end)
  const history = [],
    events = []
  for (const e of rows) (e.time < start ? history : events).push({ ...e })

  // These packets also carry targets. Use only pre-issue patch fits and
  // expanding-prefix maps for forecasts. Counts below only cross-check labels.
  const direct = JSON.parse(read('direct/' + year + '.json'))
  const density = JSON.parse(read('mixture-v1/' + year + '.json'))
  const network = read('frontier-v1/' + year + '.bin')
  assert.equal(direct.issue, year)
  assert.deepEqual([density.issue, density.through, density.pairs], [year, year - 1, (year - 2002) / 2])
  assert.equal(network.length, 12 * cells.n)
  const patches = direct.seeds[0].map(({ patch }) => ({ ...patch, origin: geodetic(patch.origin) }))
  const fit = { fit: { events: direct.eligible, years: [1973, year - 1] }, patches }
  const stats = Float32Array.from(density.maps[2])
  const rank = Float32Array.from({ length: cells.n }, (_, i) => network.readFloatLE(4 * i))
  const base = reconcile(stats, rank)

  // Use JS Cells.index consistently for replay. Rust's longitude wrapping can
  // assign an epicenter exactly on an edge to the neighboring cell.
  assert.equal(events.length, sum(direct.counts))
  assert.equal(events.length, sum(density.counts))
  return { fit, base, history, events, digests }
}
