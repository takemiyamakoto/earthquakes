// Offline descriptive replay. All fits, scales and ablations already exist.
// node scripts/direction-diagnosis.mjs [--check]
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { parseCatalog } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'
import { ranked } from './combined-diagnosis.mjs'
import { scoreFootprint } from './score-footprint.mjs'
import { evaluationRows } from './score-robust.mjs'

const file = (name) => new URL('../' + name, import.meta.url)
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const read = (name, hash) => {
  const b = readFileSync(file(name))
  if (hash) assert.equal(sha(b), hash, name)
  return b
}
const output = 'public/data/direction-diagnosis.json'
const sum = (xs, f) => xs.reduce((s, x, i) => s + f(x, i), 0)
const grid = new Cells(240)
const k = Math.ceil(grid.n * 0.05)
const hit = (m, i) => Number(m.rank[i] <= k)
const delta = (a, b, i) => hit(a, i) - hit(b, i)
const log = (a, b, i) => Math.log(a.p[i] / b.p[i])
const close = (x, y) => assert(Math.abs(x - y) < 1e-10, x + ' vs ' + y)

// The ranker normalizes its output, then casts to Float32 to choose cells.
// Convert the last selected value back to the old score scale for comparisons.
export function shiftedRank(prior, change, selected) {
  assert.equal(prior.length, change.length)
  const raw = Float64Array.from(prior, (p, i) => p * Math.exp(change[i]))
  const z = sum(raw, (x) => x)
  assert(z > 0 && Number.isFinite(z))
  const { p, rank } = ranked(Float32Array.from(raw, (x) => x / z))
  const cutoff = raw[rank.indexOf(selected)]
  // A tie across the cutoff would need an explicit secondary key.
  assert(raw.every((v, i) => v >= cutoff === rank[i] <= selected))
  return { rank, p, raw, cutoff }
}

// Count the exact epicenter cell only. This is not the number of samples
// supporting a regional patch. Mirror measured() in discovery.rs.
export function depthCounts(bytes, cells) {
  const [header, ...lines] = bytes.toString().trimEnd().split(/\r?\n/)
  assert.equal(header, 'time,latitude,longitude,depth,mag,id')
  const counts = new Uint32Array(cells.n)
  for (const line of lines) {
    const [time, lat, lon, depth] = line.split(',', 4)
    if (time >= '2024') throw new Error('Unexpected replay event in history')
    if (time < '1973' || !depth) continue
    const z = Number(depth)
    if (!(z >= 0 && z <= 700) || [5, 10, 33, 35].includes(z) || (z >= 100 && z % 50 === 0)) continue
    counts[cells.index(+lat, +lon)]++
  }
  return counts
}

// A descriptive stability check on vectors of 16 weights for the same
// features and same units. Does not estimate the accuracy of a forecast.
function agreement(fits, head, j) {
  const vectors = fits.map((f) => f[head][j])
  const cosine = (a, b) => sum(a, (x, i) => x * b[i]) / (Math.hypot(...a) * Math.hypot(...b))
  const pairs = vectors.flatMap((a, i) => vectors.slice(i + 1).map((b) => cosine(a, b)))
  const mean = (vs) => vs[0].map((_, i) => sum(vs, (v) => v[i]) / vs.length)
  const a = mean(vectors.slice(0, 6)),
    b = mean(vectors.slice(6))
  return {
    pairwiseCosine: sum(pairs, (x) => x) / pairs.length,
    earlyLateCosine: cosine(a, b),
    sameSign: sum(a, (x, i) => Number(x * b[i] > 0)),
  }
}

function inputs() {
  const data = 'public/data/',
    network = 'research/footprint/network/'
  const lock = JSON.parse(read(data + 'residual-lock.json'))
  const report = JSON.parse(read(data + 'residual-score.json'))
  for (const key of Object.keys(lock)) assert.deepEqual(report[key], lock[key], key)
  const model = JSON.parse(read(data + 'residual-model.json', lock.modelSha256))
  const prior = (path) => read(path, lock.priorSha256[path])
  const networkLock = JSON.parse(prior(network + 'network-lock.json'))
  const archive = JSON.parse(read(network + 'network-model.json', networkLock.modelSha256))
  assert.deepEqual(archive.order, ['trained', 'fixed', 'local', 'activity', 'incremental', 'history'])
  assert.deepEqual(model.order, ['residual', 'fixed', 'noGeometry', 'muted'])
  assert.deepEqual(model.effects, ['logIntensity', 'logRank', 'geometryIntensity', 'geometryRank'])
  const bytes = read(data + 'residual.bin', lock.mapsSha256)
  const effects = read(data + 'residual-effects.bin', lock.effectsSha256)
  const earlier = prior(network + 'network.bin')
  const ablations = read(data + 'residual-ablations.bin')
  const cache = '.cache/footprint/residual-ablations.bin'
  if (existsSync(file(cache))) assert.equal(sha(ablations), sha(read(cache)))
  assert.equal(ablations.length, 8 * grid.n)
  const block = (b, j) => Float32Array.from({ length: grid.n }, (_, i) => b.readFloatLE(4 * (j * grid.n + i)))
  const map = (b, j) => {
    const p = block(b, j)
    assert(p.every((v) => v > 0))
    assert(Math.abs(sum(p, (x) => x) - 1) < 1e-6)
    return ranked(p)
  }
  const maps = {
    full: map(bytes, 0),
    muted: map(bytes, 3),
    directOnly: map(ablations, 0),
    transportOnly: map(ablations, 1),
    combined: map(prior(data + 'frontier.bin'), 3),
    connected: map(earlier, 0),
    fixed: map(earlier, 1),
    local: map(earlier, 2),
    activity: map(earlier, 3),
    incremental: map(earlier, 4),
  }
  const history = JSON.parse(read('data/footprint-history.meta.json'))
  const counts = depthCounts(read('.cache/footprint/history.csv', history.sha256), grid)
  assert.equal(
    sum(counts, (x) => x),
    JSON.parse(read(data + 'direct-model.json')).eligible,
  )
  const catalog = read('data/catalog.csv', lock.catalogSha256)
  const firstMap = (b) => b.subarray(0, grid.n * 4)
  const transportScore = scoreFootprint(
    { bands: 240, area: 0.05 },
    Buffer.concat([firstMap(bytes), firstMap(ablations)]),
    catalog,
    true,
  )
  const rows = evaluationRows(catalog, grid)
  const events = parseCatalog(catalog.toString(), [])
    .filter((e) => e.time >= '2024' && e.time < '2026' && e.mag >= 4.8)
    .sort((a, b) => Date.parse(a.time) - Date.parse(b.time))
  assert.equal(events.length, rows.length)
  for (const [j, e] of events.entries()) {
    assert.equal(rows[j].time, Date.parse(e.time))
    assert.equal(rows[j].cell, grid.index(e.lat, e.lon))
    rows[j].id = e.id
    rows[j].place = e.place
  }
  return {
    rows,
    counts,
    maps,
    transportScore,
    model,
    archive,
    reference: report.comparisons,
    shift: block(effects, 1),
    geometry: block(effects, 3),
    sources: {
      catalog: lock.catalogSha256,
      history: history.sha256,
      model: lock.modelSha256,
      effects: lock.effectsSha256,
      maps: lock.mapsSha256,
      network: sha(earlier),
      networkModel: networkLock.modelSha256,
      combined: lock.priorSha256[data + 'frontier.bin'],
      ablations: sha(ablations),
    },
  }
}

export function diagnoseDirection() {
  const { rows, counts, maps, shift, geometry, model, archive, reference, sources, transportScore } = inputs()
  const { full, muted, combined, incremental, directOnly, transportOnly, connected, local, activity, fixed } =
    maps
  const all = Array.from(counts.keys())
  const byCell = new Map()
  for (const row of rows) {
    if (!byCell.has(row.cell)) byCell.set(row.cell, [])
    byCell.get(row.cell).push(row)
  }
  const occupied = [...byCell.keys()]
  const after = shiftedRank(incremental.p, shift, k)
  const before = { ...incremental, raw: incremental.p, cutoff: incremental.p[incremental.rank.indexOf(k)] }
  assert(all.every((i) => !delta(after, full, i) && !delta(before, combined, i)))
  const at = (m, threshold) => {
    const chosen = all.filter((i) => m.raw[i] >= threshold.cutoff)
    return { cells: chosen.length, hits: sum(chosen, (i) => byCell.get(i)?.length ?? 0) }
  }
  const boundary = {
    priorCutoff: before.cutoff,
    correctedCutoff: after.cutoff,
    combined: at(before, before),
    shiftOnly: at(after, before),
    cutoffOnly: at(before, after),
    residual: at(after, after),
  }
  const score = (a, b, sample) => {
    const total = sum(sample, (r) => log(a, b, r.cell))
    return {
      events: sample.length,
      hits: sum(sample, (r) => delta(a, b, r.cell)),
      nats: total,
      gain: sample.length ? total / sample.length : null,
    }
  }
  const time = (a, b, sample) => ({
    all: score(a, b, sample),
    first: score(
      a,
      b,
      sample.filter((r) => r.first),
    ),
    repeats: score(
      a,
      b,
      sample.filter((r) => !r.first),
    ),
  })
  function compare(a, b) {
    const moves = (sign) => {
      const ids = all.filter((i) => delta(a, b, i) === sign)
      return {
        cells: ids.length,
        occupied: ids.filter((i) => byCell.has(i)).length,
        events: sum(ids, (i) => byCell.get(i)?.length ?? 0),
        noDepths: ids.filter((i) => !counts[i]).length,
      }
    }
    return {
      added: moves(1),
      removed: moves(-1),
      ...time(a, b, rows),
      changed: score(
        a,
        b,
        rows.filter((r) => delta(a, b, r.cell)),
      ),
      withoutTen: score(
        a,
        b,
        rows.filter((r) => r.depth !== 10),
      ),
      independent: score(
        a,
        b,
        rows.filter((r) => r.independent),
      ),
    }
  }
  const comparisons = {
    residualVsCombined: compare(full, combined),
    transportWithDirect: compare(full, directOnly),
    transportAlone: compare(transportOnly, muted),
    directWithTransport: compare(full, transportOnly),
    directAlone: compare(directOnly, muted),
    connectedVsLocal: compare(connected, local),
    connectedVsActivity: compare(connected, activity),
    incrementalVsFixed: compare(incremental, fixed),
  }
  assert.equal(transportScore.hits - transportScore.historyHits, comparisons.transportWithDirect.all.hits)
  close(transportScore.gain, comparisons.transportWithDirect.all.gain)
  for (const [name, a] of Object.entries({
    starting: combined,
    muted,
    network: connected,
    networkLocal: local,
    networkActivity: activity,
    networkFixed: fixed,
    incremental,
  })) {
    const s = score(full, a, rows),
      r = reference[name]
    assert.equal(s.hits, r.hits - r.historyHits, name)
    close(s.gain, r.gain)
  }
  function describe(i) {
    const sample = byCell.get(i)
    return {
      cell: i,
      id: sample[0].id,
      place: sample[0].place,
      events: sample.length,
      months: sum(sample, (r) => Number(r.first)),
      depths: counts[i],
      priorRank: before.rank[i],
      shiftedRank: after.rank[i],
      priorLogMargin: Math.log(before.raw[i] / before.cutoff),
      logShift: shift[i],
      geometryLogShift: geometry[i],
      shiftedLogMargin: Math.log(after.raw[i] / after.cutoff),
      combined: combined.rank[i],
      full: full.rank[i],
      muted: muted.rank[i],
      directOnly: directOnly.rank[i],
      transportOnly: transportOnly.rank[i],
      transportNats: sample.length * log(full, directOnly, i),
      networkNats: sample.length * log(connected, local, i),
    }
  }
  const cases = occupied
    .filter((i) => [combined, muted, directOnly, transportOnly].some((m) => delta(full, m, i)))
    .map(describe)
  const losses = occupied
    .map((i) => [i, byCell.get(i).length * log(full, directOnly, i)])
    .sort((a, b) => a[1] - b[1] || a[0] - b[0])
  const worst = losses[0][0]
  const support = [0, 1, 10, 100].map((minimum, j, bins) => {
    const maximum = bins[j + 1] ?? Infinity
    const sample = rows.filter((r) => counts[r.cell] >= minimum && counts[r.cell] < maximum)
    return {
      minimum,
      cells: new Set(sample.map((r) => r.cell)).size,
      ...time(full, directOnly, sample),
      residualVsCombined: score(full, combined, sample),
      connectedVsLocal: score(connected, local, sample),
    }
  })
  const chosen = (m) => m.validation[m.selected]
  const a = chosen(archive.maps.trained),
    b = chosen(archive.maps.local)
  const validation = (x, y) => {
    assert.equal(x.history, y.history)
    assert.equal(x.events, y.events)
    return { events: x.events, hits: x.hits - y.hits, gain: (x.log - y.log) / x.events }
  }
  const stability = (head) =>
    Object.fromEntries(
      ['activity', 'transport', 'direct'].map((name, j) => [name, agreement(model.models[0], head, j)]),
    )
  return {
    cells: grid.n,
    selected: k,
    events: rows.length,
    transportScore,
    notes: [
      'Exploratory 2024–25 replay. Hits and natural log scores subtract the second map from the first. Nats are totals and gain is the mean per event.',
      'Shift only and cutoff only use different areas for accounting. All scored maps use the same 5% area.',
      'Transport with Direct compares full to Direct only. Transport alone compares transport only to both muted. Every arm retains the original priors and the activity block.',
      'Depth support counts eligible 1973–2023 M4+ depths in the exact cell. It excludes defaults and does not count neighboring data. Bins run up to the next minimum.',
      'Cases include every occupied cell whose selection changed vs Combined or any geometry ablation. Ranks prior and shifted precede reconciliation. Other ranks use projected probabilities.',
      'The largest loss cell was selected after scoring. First counts one event per cell and UTC month. The remaining events are repeats.',
    ],
    boundary,
    comparisons,
    cases,
    support,
    transportLoss: {
      largest: describe(worst),
      withoutLargest: time(
        full,
        directOnly,
        rows.filter((r) => r.cell !== worst),
      ),
    },
    earlier: {
      issues: model.models[0].map((f) => f.issue),
      rank: stability('rank'),
      intensity: stability('intensity'),
      connectedVsLocal: validation(a.total, b.total),
      pairs: a.periods.map((p, j) => validation(p, b.periods[j])),
    },
    sources,
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const args = process.argv.slice(2)
  if (args.length > 1 || (args.length && args[0] !== '--check'))
    throw new Error('Usage: node scripts/direction-diagnosis.mjs [--check]')
  const contents = JSON.stringify(diagnoseDirection(), null, 2) + '\n'
  if (args.length) assert.equal(read(output).toString(), contents)
  else writeFileSync(file(output), contents)
}
