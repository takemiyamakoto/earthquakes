// Descriptive only. Compare the locked Network and Density forecasts using
// the same cells, catalog, area budget and paired bootstrap as the replay.
// From the repository root, run node scripts/leader-diagnosis.mjs [--check].
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { parseCatalog } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'
import { scoreFootprint } from './score-footprint.mjs'
import { evaluationRows } from './score-robust.mjs'

const at = (name) => new URL('../' + name, import.meta.url)
const sha = (input) => createHash('sha256').update(input).digest('hex')
const sum = (rows, f) => rows.reduce((s, row) => s + f(row), 0)
const read = (name, hash) => {
  const b = readFileSync(at(name))
  if (hash) assert.equal(sha(b), hash, name)
  return b
}
const bands = 240,
  area = 0.05
const grid = new Cells(bands)
const selected = Math.ceil(area * grid.n)

function locked(base, catalogSha256, lockHash) {
  const lock = JSON.parse(read(base + '-lock.json', lockHash))
  const model = JSON.parse(read(base + '-model.json', lock.modelSha256))
  const binary = read(base + '.bin', lock.mapsSha256)
  const score = JSON.parse(read(base + '-score.json'))
  assert.equal(score.catalogSha256, catalogSha256)
  assert.equal(score.mapsSha256, lock.mapsSha256)
  assert.deepEqual(
    [model.issue, model.through, model.minimum, model.bands, model.area, model.trainingTargetsAtIssue],
    [2024, 2025, 4.8, bands, area, 0],
  )
  assert.deepEqual([model.trainingThrough, model.validationThrough], [2015, 2023])
  const width = 4 * grid.n
  assert.equal(binary.length, width * model.order.length)
  const map = (name) => {
    const j = model.order.indexOf(name)
    assert(j >= 0, name)
    const bytes = binary.subarray(width * j, width * (j + 1))
    const p = Float64Array.from({ length: grid.n }, (_, i) => bytes.readFloatLE(i * 4))
    assert(p.every((v) => v > 0 && Number.isFinite(v)))
    assert(Math.abs(sum(p, (v) => v) - 1) < 1e-6)
    const rank = new Uint32Array(grid.n)
    Array.from(p.keys())
      .sort((a, b) => p[b] - p[a] || a - b)
      .forEach((i, k) => (rank[i] = k + 1))
    return { bytes, p, rank }
  }
  return { model, lock, map }
}

// The original validation fits stopped at 2015. Both report scores vs the
// shared history map, except for the incremental stage, which starts at 30 km.
function validation(network, density) {
  const periods = (m) => m.validation[m.selected].periods
  const fixed = periods(network.maps.fixed)
  const incremental = periods(network.maps.incremental)
  assert.equal(network.maps.fixed.reference, 'history')
  assert.equal(network.maps.incremental.reference, 'fixed')
  const pairs = density.validation.withoutSurface.map(({ issue, events, hits, gain }, i) => {
    const a = incremental[i],
      b = fixed[i]
    assert.equal(issue, network.validationIssues[i])
    assert.equal(events, a.events)
    assert.equal(events, b.events)
    assert.equal(b.hits, a.history)
    assert.equal(b.history, density.validation.history[i].hits)
    return {
      issue,
      events,
      incrementalHits: a.hits,
      depthHits: hits,
      depthLogGain: gain - (a.log + b.log) / events,
    }
  })
  const events = sum(pairs, (r) => r.events)
  assert.equal(events, network.validationTargets)
  assert.equal(events, density.validationEvents)
  return {
    events,
    incrementalHits: sum(pairs, (r) => r.incrementalHits),
    depthHits: sum(pairs, (r) => r.depthHits),
    depthLogGain: sum(pairs, (r) => r.depthLogGain * r.events) / events,
    pairs,
  }
}

// Partition every cell, including empty ones. The log ratio for an observed
// cell equals the log ratio of group masses plus the log ratio conditional
// on the group. Grouping changes neither forecast nor its score.
export function partition(incremental, depth, counts, cutoff) {
  const groups = {}
  for (let i = 0; i < counts.length; i++) {
    const a = incremental.rank[i] <= cutoff
    const b = depth.rank[i] <= cutoff
    const key = a ? (b ? 'both' : 'incrementalOnly') : b ? 'depthOnly' : 'neither'
    const g = (groups[key] ??= {
      cells: 0,
      occupied: 0,
      events: 0,
      incrementalMass: 0,
      depthMass: 0,
      depthLogTotal: 0,
    })
    g.cells++
    g.occupied += Number(counts[i] > 0)
    g.events += counts[i]
    g.incrementalMass += incremental.p[i]
    g.depthMass += depth.p[i]
    g.depthLogTotal += counts[i] * Math.log(depth.p[i] / incremental.p[i])
  }
  for (const g of Object.values(groups)) {
    g.massLogTotal = g.events * Math.log(g.depthMass / g.incrementalMass)
    g.withinLogTotal = g.depthLogTotal - g.massLogTotal
  }
  return groups
}

function summarize(rows, incremental, depth, k = selected) {
  const hits = (m) => sum(rows, ({ cell }) => Number(m.rank[cell] <= k))
  return {
    events: rows.length,
    incrementalHits: hits(incremental),
    depthHits: hits(depth),
    depthLogGain: sum(rows, ({ cell }) => Math.log(depth.p[cell] / incremental.p[cell])) / rows.length,
  }
}

function examples(byCell, maps) {
  const { incremental, depth, fixed } = maps
  const cells = [...byCell.keys()]
  const logTotal = (i) => byCell.get(i).length * Math.log(depth.p[i] / incremental.p[i])
  const count = (i) => byCell.get(i).length
  const only = (a, b) => cells.filter((i) => a.rank[i] <= selected && b.rank[i] > selected)
  const largest = (list, f) => list.toSorted((a, b) => f(b) - f(a) || a - b)[0]
  function describe(cell) {
    const rows = byCell.get(cell)
    const { id, time, place } = rows[0]
    return {
      cell,
      id,
      place,
      first: time,
      last: rows.at(-1).time,
      events: rows.length,
      months: new Set(rows.map((e) => e.time.slice(0, 7))).size,
      exactTen: sum(rows, (e) => Number(e.depth === 10)),
      ranks: Object.fromEntries(Object.entries(maps).map(([name, m]) => [name, m.rank[cell]])),
      depthLogTotal: logTotal(cell),
    }
  }
  return {
    largestIncrementalOnly: describe(largest(only(incremental, depth), count)),
    largestDepthOnly: describe(largest(only(depth, incremental), count)),
    largestIncrementalOverFixed: describe(largest(only(incremental, fixed), count)),
    largestDepthLogGain: describe(largest(cells, logTotal)),
    largestDepthLogLoss: describe(largest(cells, (i) => -logTotal(i))),
  }
}

export function diagnose() {
  const catalog = read('data/catalog.csv')
  const catalogSha256 = sha(catalog)
  const d = locked('public/data/density', catalogSha256)
  const n = locked('research/footprint/network/network', catalogSha256, d.lock.networkLockSha256)
  const history = n.map('history')
  assert(history.bytes.equals(d.map('history').bytes))
  const incremental = n.map('incremental'),
    depth = d.map('depthOnly')
  const maps = {
    history,
    networkActivity: n.map('activity'),
    fixed: n.map('fixed'),
    incremental,
    densityActivity: d.map('activity'),
    depth,
    density: d.map('trained'),
  }
  const rows = evaluationRows(catalog, grid)
  const events = parseCatalog(catalog.toString(), [])
    .filter((e) => e.time >= '2024' && e.time < '2026' && e.mag >= 4.8)
    .sort((a, b) => Date.parse(a.time) - Date.parse(b.time))
  assert.equal(rows.length, events.length)
  const byCell = new Map()
  const counts = new Uint32Array(grid.n)
  const unique = []
  for (const [i, row] of rows.entries()) {
    const e = events[i]
    assert.equal(row.time, Date.parse(e.time))
    assert.equal(row.cell, grid.index(e.lat, e.lon))
    if (counts[row.cell]++ === 0) {
      byCell.set(row.cell, [])
      unique.push(row)
    }
    byCell.get(row.cell).push(e)
  }
  const firstPerMonth = rows.filter((r) => r.first)
  const sample = (list) => summarize(list, incremental, depth)
  const samples = {
    all: sample(rows),
    2024: sample(rows.filter((r) => r.year === 2024)),
    2025: sample(rows.filter((r) => r.year === 2025)),
    firstPerMonth: sample(firstPerMonth),
    repeats: sample(rows.filter((r) => !r.first)),
    uniqueCells: sample(unique),
    independent: sample(rows.filter((r) => r.independent)),
    withoutTen: sample(rows.filter((r) => r.depth !== 10)),
  }
  const score = scoreFootprint(
    { area, bands },
    Buffer.concat([depth.bytes, incremental.bytes]),
    catalog,
    true,
  )
  assert.equal(score.hits, samples.all.depthHits)
  assert.equal(score.historyHits, samples.all.incrementalHits)
  assert(Math.abs(score.gain - samples.all.depthLogGain) < 1e-12)
  const { hitRateInterval, interval, ...settings } = score.bootstrap
  const areaChecks = [1, 2, 3, 4, 5, 6, 10, 20].map((percent) => {
    const k = Math.ceil((grid.n * percent) / 100)
    const { incrementalHits, depthHits } = summarize(rows, incremental, depth, k)
    return { area: percent / 100, selected: k, incrementalHits, depthHits }
  })
  const stages = Object.fromEntries(
    Object.entries(maps).map(([name, map]) => {
      const full = summarize(rows, history, map)
      const first = summarize(firstPerMonth, history, map)
      return [
        name,
        {
          hits: full.depthHits,
          gainOverHistory: full.depthLogGain,
          firstPerMonthHits: first.depthHits,
          firstPerMonthGainOverHistory: first.depthLogGain,
        },
      ]
    }),
  )
  return {
    issue: 2024,
    through: 2025,
    minimum: 4.8,
    area,
    selected,
    cells: grid.n,
    notes: [
      'Descriptive replay of previously inspected years. The official hit area remains 5%.',
      'Validation uses the original 2016–23 selection results with training through 2015.',
      'Depth means Depth stats. Fixed means Network 30 km. Repeats follow the first event per cell and UTC month.',
      'Depth log gains subtract Incremental depth in nats per event. Log totals are sums in nats.',
      'Mass totals compare the probability assigned to each entire group. Within totals compare allocations conditional on that group.',
      'Hit interval is Incremental depth minus Depth stats as a fraction. Log interval is Depth stats minus Incremental depth.',
      'Examples are selected after scoring. Each place and ID refer to the first event in the cell.',
    ],
    validation: validation(n.model, d.model),
    stages,
    score,
    samples,
    intervals: {
      ...settings,
      incrementalHitRate: [-hitRateInterval[1], -hitRateInterval[0]],
      depthLogGain: interval,
    },
    groups: partition(incremental, depth, counts, selected),
    areaChecks,
    examples: examples(byCell, maps),
    sources: { catalogSha256, networkSha256: n.lock.mapsSha256, densitySha256: d.lock.mapsSha256 },
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const args = process.argv.slice(2)
  if (args.length > 1 || (args.length && args[0] !== '--check'))
    throw new Error('Usage: node scripts/leader-diagnosis.mjs [--check]')
  const path = 'public/data/leader-diagnosis.json'
  const report = JSON.stringify(diagnose(), null, 2) + '\n'
  if (args.length) assert.equal(read(path).toString(), report)
  else writeFileSync(at(path), report)
}
