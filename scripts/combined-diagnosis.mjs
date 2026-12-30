// Post-replay attribution only. This script writes no forecast and fits nothing.
// node scripts/combined-diagnosis.mjs [--check]
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { parseCatalog } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'
import { evaluationRows } from './score-robust.mjs'

const at = (name) => new URL('../' + name, import.meta.url)
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
function read(name, digest) {
  const bytes = readFileSync(at(name))
  if (digest) assert.equal(sha(bytes), digest, name)
  return bytes
}
const data = 'public/data/'
const grid = new Cells(240)
const area = 0.05
const selected = Math.ceil(area * grid.n)
const sum = (rows, f) => rows.reduce((n, v) => n + f(v), 0)
export function ranked(p) {
  const rank = new Uint32Array(p.length)
  Array.from(p.keys())
    .sort((i, j) => p[j] - p[i] || i - j)
    .forEach((i, j) => (rank[i] = j + 1))
  return { p, rank }
}

// Mirror frontier/learn.rs. Move mass only at the common boundary, maintaining
// the Float32 gap even when many cells cross it. Empty cells stay in the sum.
export function project(intensity, rank, k) {
  assert.equal(intensity.length, rank.length)
  assert(k > 0 && k < rank.length && intensity.every((p) => p > 0 && Number.isFinite(p)))
  const clip = (i, b) => (rank[i] <= k ? Math.max(intensity[i], 1.000001 * b) : Math.min(intensity[i], b))
  let lo = 0,
    hi = intensity.reduce((a, b) => Math.max(a, b), 0)
  for (let j = 0; j < 50; j++) {
    const b = (lo + hi) / 2
    let net = 0
    for (let i = 0; i < rank.length; i++) net += clip(i, b) - intensity[i]
    if (net > 0) hi = b
    else lo = b
  }
  const raw = Float64Array.from(rank, (_, i) => clip(i, hi))
  const z = sum(raw, (v) => v)
  const map = ranked(Float32Array.from(raw, (v) => v / z))
  assert(rank.every((r, i) => r <= k === map.rank[i] <= k))
  return map
}

// Average the mask change before and after the change in intensities.
// This splits the interaction equally and recovers the total exactly.
export function attribute(gain, maskOnly, intensityOnly) {
  const maskGain = 0.5 * (maskOnly + gain - intensityOnly)
  return { maskOnly, intensityOnly, maskGain, intensityGain: gain - maskGain }
}

function maps() {
  const lock = JSON.parse(read(data + 'frontier-lock.json'))
  const model = JSON.parse(read(data + 'frontier-model.json', lock.modelSha256))
  assert.deepEqual(model.order, ['frontier', 'fixed', 'noGeometry', 'initial'])
  assert.deepEqual(model.details, ['incremental', 'occupancy', 'intensity', 'rank'])
  const floats = (file, hash, count) => {
    const bytes = read(data + file, hash)
    assert.equal(bytes.length, 4 * count * grid.n)
    return Float32Array.from({ length: count * grid.n }, (_, i) => bytes.readFloatLE(4 * i))
  }
  const block = (x, j) => x.subarray(j * grid.n, (j + 1) * grid.n)
  const issued = floats('frontier.bin', lock.mapsSha256, 4)
  const details = floats('frontier-details.bin', lock.detailsSha256, 4)
  const density = floats('density.bin', lock.priorSha256[data + 'density.bin'], 5)
  const bytes = read(data + 'frontier-effects.bin')
  assert.equal(bytes.length, 12 * grid.n)
  const effect = (i, j) => bytes.readFloatLE(12 * i + 4 * j)
  const frontier = ranked(block(issued, 0))
  const combined = ranked(block(issued, 3))
  const incremental = ranked(block(details, 0))
  const intensity = block(details, 2)
  const ranking = ranked(block(details, 3))
  const stats = block(density, 4)
  const simple = project(stats, incremental.rank, selected)
  const full = project(intensity, ranking.rank, selected)
  assert.deepEqual(simple.p, combined.p)
  // Frontier projected in double precision before storing the intermediate
  // intensities. The stored values round to Float32 before reconstruction.
  const rounding = full.p.reduce((v, p, i) => Math.max(v, Math.abs(p / frontier.p[i] - 1)), 0)
  assert(rounding < 2e-7)
  assert(full.rank.every((r, i) => r <= selected === frontier.rank[i] <= selected))
  // A log contribution is the full score minus the score with the block
  // zeroed, after clipping. Undo it multiplicatively before normalization.
  const rawRank = Float64Array.from(ranking.p, (p, i) => p * Math.exp(-effect(i, 2)))
  const z = sum(rawRank, (x) => x)
  const mutedRank = ranked(Float32Array.from(rawRank, (x) => x / z))
  function muted(months, repeats, boundary) {
    const p = Float64Array.from(
      intensity,
      (v, i) => v * Math.exp(-(months ? effect(i, 0) : 0) - (repeats ? effect(i, 1) : 0)),
    )
    return project(p, boundary ? mutedRank.rank : ranking.rank, selected)
  }
  return {
    lock,
    model,
    rounding,
    effectsSha256: sha(bytes),
    frontier,
    combined,
    mask: project(stats, ranking.rank, selected),
    rate: project(intensity, incremental.rank, selected),
    muted: {
      months: muted(true, false, false),
      repeats: muted(false, true, false),
      ranking: muted(false, false, true),
      all: muted(true, true, true),
    },
  }
}

export function diagnose() {
  const { lock, model, rounding, effectsSha256, frontier, combined, mask, rate, muted } = maps()
  const catalog = read('data/catalog.csv', lock.catalogSha256)
  const previous = JSON.parse(read(data + 'frontier-score.json'))
  for (const k of Object.keys(lock)) assert.deepEqual(previous[k], lock[k])
  const reference = previous.comparisons.initial
  const rows = evaluationRows(catalog, grid)
  const events = parseCatalog(catalog.toString(), [])
    .filter((e) => e.time >= '2024' && e.time < '2026' && e.mag >= 4.8)
    .sort((a, b) => Date.parse(a.time) - Date.parse(b.time))
  assert.equal(events.length, rows.length)
  const cells = new Map()
  for (const [j, row] of rows.entries()) {
    const e = events[j]
    assert.equal(Date.parse(e.time), row.time)
    assert.equal(grid.index(e.lat, e.lon), row.cell)
    if (!cells.has(row.cell)) cells.set(row.cell, [])
    cells.get(row.cell).push(row)
    row.id = e.id
    row.place = e.place
  }
  const hit = (m, i) => Number(m.rank[i] <= selected)
  const change = (i) => hit(frontier, i) - hit(combined, i)
  const log = (a, b, i) => Math.log(a.p[i] / b.p[i])
  const difference = (sample, other) => ({
    hits: sum(sample, ({ cell }) => hit(frontier, cell) - hit(other, cell)),
    gain: sum(sample, ({ cell }) => log(frontier, other, cell)) / sample.length,
  })
  function summarize(sample) {
    const gain = difference(sample, combined).gain
    const vsBase = (m) => sum(sample, ({ cell }) => log(m, combined, cell)) / sample.length
    const direct = difference(sample, muted.all)
    return {
      events: sample.length,
      frontierHits: sum(sample, ({ cell }) => hit(frontier, cell)),
      combinedHits: sum(sample, ({ cell }) => hit(combined, cell)),
      gained: sum(sample, ({ cell }) => Number(change(cell) > 0)),
      lost: sum(sample, ({ cell }) => Number(change(cell) < 0)),
      gain,
      ...attribute(gain, vsBase(mask), vsBase(rate)),
      geometryHits: direct.hits,
      geometryGain: direct.gain,
    }
  }
  const ids = [...cells.keys()]
  const count = (i) => cells.get(i).length
  const nats = (i) => count(i) * log(frontier, combined, i)
  function example(list, metric) {
    const cell = list.toSorted((a, b) => metric(b) - metric(a) || a - b)[0]
    const observations = cells.get(cell)
    const { id, place } = observations[0]
    return {
      cell,
      id,
      place,
      events: count(cell),
      months: sum(observations, (r) => Number(r.first)),
      exactTen: sum(observations, (r) => Number(r.depth === 10)),
      logTotal: nats(cell),
      frontierRank: frontier.rank[cell],
      combinedRank: combined.rank[cell],
    }
  }
  const gains = ids.filter((i) => change(i) > 0),
    losses = ids.filter((i) => change(i) < 0)
  const geometryExample = (sign) => {
    const changed = ids.filter((i) => hit(frontier, i) - hit(muted.all, i) === sign)
    const result = example(changed, count)
    return { ...result, mutedRank: muted.all.rank[result.cell] }
  }
  const examples = {
    largestGeometryGain: geometryExample(1),
    largestGeometryLoss: geometryExample(-1),
    largestGain: example(gains, count),
    largestLoss: example(losses, count),
    largestLogGain: example(ids, nats),
    largestLogLoss: example(ids, (i) => -nats(i)),
  }
  const samples = {
    all: summarize(rows),
    2024: summarize(rows.filter((r) => r.year === 2024)),
    2025: summarize(rows.filter((r) => r.year === 2025)),
    firstPerMonth: summarize(rows.filter((r) => r.first)),
    repeats: summarize(rows.filter((r) => !r.first)),
    uniqueCells: summarize([...cells.values()].map((list) => list[0])),
    independent: summarize(rows.filter((r) => r.independent)),
    withoutTen: summarize(rows.filter((r) => r.depth !== 10)),
    withoutLargestLoss: summarize(rows.filter((r) => r.cell !== examples.largestLogLoss.cell)),
  }
  assert.equal(samples.all.frontierHits, reference.hits)
  assert.equal(samples.all.combinedHits, reference.historyHits)
  assert(Math.abs(samples.all.gain - reference.gain) < 1e-12)
  const v = model.validation
  return {
    cells: grid.n,
    area,
    selected,
    notes: [
      'Exploratory 2024–25 replay. Every sample uses the original worldwide cutoff. Examples and the excluded cell were identified after scoring.',
      'Gain means Frontier minus the simple combined map in nats per event. The simple map projects Depth stats probabilities onto the Incremental depth selection.',
      'Mask only changes the selected set and intensity only changes the input probabilities. The two gain contributions average both orders of replacement.',
      'Geometry compares Frontier with its 16 explicit shape terms muted at inference. All coefficients and earlier maps stay fixed, including the geometry information they already contain. Single-channel changes need not add to the joint change.',
      'Reconstructed intermediate and muted values use published Float32 arrays. The maximum relative reconstruction error describes Frontier before muting. The simple map reproduces exactly.',
    ],
    validation: {
      events: model.validationEvents,
      frontierHits: v.hits,
      combinedHits: v.initial.hits,
      gain: v.vsInitial,
    },
    exchanges: {
      cells: frontier.rank.reduce((n, _, i) => n + Number(change(i) > 0), 0),
      occupiedGained: gains.length,
      occupiedLost: losses.length,
    },
    samples,
    geometry: Object.fromEntries(Object.entries(muted).map(([key, map]) => [key, difference(rows, map)])),
    examples,
    intervals: reference.bootstrap,
    maxRelativeError: rounding,
    sources: {
      mapsSha256: lock.mapsSha256,
      detailsSha256: lock.detailsSha256,
      catalogSha256: lock.catalogSha256,
      densitySha256: lock.priorSha256[data + 'density.bin'],
      effectsSha256,
    },
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const args = process.argv.slice(2)
  if (args.length > 1 || (args.length && args[0] !== '--check'))
    throw new Error('Usage: node scripts/combined-diagnosis.mjs [--check]')
  const path = data + 'combined-diagnosis.json'
  const contents = JSON.stringify(diagnose(), null, 2) + '\n'
  if (args.length) assert.equal(read(path).toString(), contents)
  else writeFileSync(at(path), contents)
}
