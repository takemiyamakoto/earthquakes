// All inputs, including the comparison lock and catalog, live in a temporary tree.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import test from 'node:test'
import { consistencyChecks, evaluationRows, replayRobust } from '../scripts/score-robust.mjs'
import { Cells } from '../src/outlook.ts'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const crate = 'research/robust/'
const results = crate + 'results/'
const prior = 'research/footprint/network/'
const files = [
  crate + 'src/main.rs', crate + 'src/fit.rs', crate + 'Cargo.toml', crate + 'Cargo.lock',
  'research/patches/src/lib.rs', 'research/patches/src/patch.rs',
  'research/atlas/src/geo.rs', 'research/atlas/src/data.rs', 'research/atlas/src/grid.rs',
  'research/footprint/src/main.rs', 'research/footprint/src/discovery.rs',
  'research/footprint/src/direct.rs', 'research/footprint/src/layers.rs',
  'research/outlook/src/fold.rs', 'scripts/setup-makoto.sh',
  'scripts/score-robust.mjs', 'scripts/score-footprint.mjs', 'src/outlook.ts', 'src/catalog.ts',
]
const order = ['real', 'history', 'fixed', ...Array.from({ length: 9 }, (_, i) => 'shuffle' + (i + 1))]
const model = {
  bands: 240, areas: [0.02, 0.04, 0.05, 0.06, 0.1], issue: 2024, through: 2025, minimum: 4.8,
  trainingThrough: 2015, validationThrough: 2023, targetsAtIssue: 0, order,
}
const grid = new Cells(model.bands)
const longitudes = [180, -100, -40, 0, 70, 130]
const cells = longitudes.map((lon) => grid.index(0, lon))

function normalized(weights) {
  const sum = weights.reduce((a, b) => a + b, 0)
  const bytes = Buffer.alloc(4 * grid.n)
  weights.forEach((v, i) => bytes.writeFloatLE(v / sum, 4 * i))
  return bytes
}

function favored(indices) {
  const weights = new Float64Array(grid.n).fill(1)
  for (const i of indices) weights[i] = 2
  return normalized(weights)
}

// One occupied cell between each pair of area cutoffs.
function spread() {
  const weights = Float64Array.from({ length: grid.n }, (_, i) => grid.n - i)
  const shares = [0.01, 0.03, 0.045, 0.055, 0.08, 0.2]
  cells.forEach((cell, i) => {
    const other = Math.floor(shares[i] * grid.n)
    const value = weights[cell]
    weights[cell] = weights[other]
    weights[other] = value
  })
  return normalized(weights)
}

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'atlas-robust-'))
  t.after(() => rmSync(root, { recursive: true, force: true }))
  const put = (file, data) => {
    const path = join(root, file)
    mkdirSync(dirname(path), { recursive: true })
    writeFileSync(path, Buffer.isBuffer(data) ? data : JSON.stringify(data))
  }
  const get = (file) => JSON.parse(readFileSync(join(root, file)))
  const real = favored(cells), single = cells.map((i) => favored([i]))
  const bytes = Buffer.concat([real, single[0], single[1], ...single, real, spread(), favored([])])
  for (const file of files) put(file, Buffer.from('// ' + file))
  put(crate + 'design.json', { experiment: 'synthetic' })
  put(results + 'model.json', model)
  put(results + 'maps.bin', bytes)

  function references() {
    const earlier = Buffer.from(JSON.stringify({
      bands: model.bands, order: ['trained', 'fixed', 'local', 'activity', 'incremental', 'history'],
    }))
    const maps = Buffer.concat([single[0], single[1], real, single[2], single[3], single[4]])
    put(prior + 'network-model.json', earlier)
    put(prior + 'network.bin', maps)
    put(prior + 'network-lock.json', { modelSha256: sha(earlier), mapsSha256: sha(maps) })
    const events = [
      ['2025-01-01', 0, 70],
      ['2025-01-01', 0, 130],
      ['2024-01-02', 0, -100, 10],
      ['2024-01-01', 0, 180, 10],
      ['2024-01-01', 0, -100],
      ['2024-01-01', 0, -100],
      ['2024-01-01', 0, -40],
      ['2024-01-01', 0, 0],
      ['2023-12-02', 0, -179.8, 20, 4.8], // 30 days, across the seam
      ['2023-12-01', 0, -100],             // outside the time window
      ['2023-12-31', 0, -40, 20, 4.7],     // too small
      ['2023-12-31', (100 / 6371) * 180 / Math.PI, 0], // exactly 100 km
    ]
    const lines = events.map(([date, lat, lon, d = 20, m = 5], i) =>
      `e${i},${date}T00:00:00.000Z,${lat},${lon},${d},${m},Sample`)
    const catalog = Buffer.from(['id,time,latitude,longitude,depth,mag,place', ...lines].join('\n') + '\n')
    put('data/catalog.csv', catalog)
    put('public/data/footprint-score.json', { catalogSha256: sha(catalog) })
  }
  return { root, put, get, bytes, references }
}

test('the offline freeze covers the design, both score scripts, grid, crate, model and maps', (t) => {
  const { root, get, put, bytes } = fixture(t)
  assert.throws(() => replayRobust(root), /lock.json/)
  replayRobust(root, true)
  const lock = get(results + 'lock.json')
  assert.equal(lock.mapsSha256, sha(bytes))
  assert.deepEqual(Object.keys(lock.sourceSha256).sort(), files.toSorted())
  assert.throws(() => replayRobust(root, true), { code: 'EEXIST' })
  for (const path of [...files, crate + 'design.json', results + 'model.json', results + 'maps.bin']) {
    const saved = readFileSync(join(root, path))
    put(path, Buffer.concat([saved, Buffer.from(' ')]))
    assert.throws(() => replayRobust(root), /changed since the freeze/)
    put(path, saved)
  }
  put(crate + 'src/extra.rs', Buffer.from('// newly included file'))
  assert.throws(() => replayRobust(root), /changed since the freeze/)
  assert.ok(!existsSync(join(root, results + 'score.json')))
})

test('freeze checks the time split, cutoffs, order and all twelve maps', (t) => {
  const { root, put, bytes } = fixture(t)
  for (const change of [{ targetsAtIssue: 1 }, { validationThrough: 2024 }, { order: order.toReversed() }, { areas: [0.05] }]) {
    put(results + 'model.json', { ...model, ...change })
    assert.throws(() => replayRobust(root, true), /Unexpected robust model/)
  }
  put(results + 'model.json', model)
  put(results + 'maps.bin', bytes.subarray(4))
  assert.throws(() => replayRobust(root, true), /Incomplete/)
  bytes.writeFloatLE(NaN, bytes.length - 4)
  put(results + 'maps.bin', bytes)
  assert.throws(() => replayRobust(root, true), /normalized map for shuffle9/)
})

test('the previous activity map, its ordering and the evaluation catalog are verified', (t) => {
  const { root, put, get, references } = fixture(t)
  replayRobust(root, true)
  references()
  for (const path of [prior + 'network.bin', prior + 'network-model.json']) {
    put(path, {})
    assert.throws(() => replayRobust(root), /earlier activity forecast/)
    references()
  }
  const model = get(prior + 'network-model.json')
  model.order.reverse()
  put(prior + 'network-model.json', model)
  put(prior + 'network-lock.json', { ...get(prior + 'network-lock.json'), modelSha256: sha(JSON.stringify(model)) })
  assert.throws(() => replayRobust(root), /earlier activity forecast/)
  references()
  put('data/catalog.csv', Buffer.from('changed'))
  assert.throws(() => replayRobust(root), /Unmatched evaluation catalog/)
})

test('a grid cell crossing a sector boundary belongs wholly to the sector of its center', () => {
  const catalog = Buffer.from([
    'id,time,latitude,longitude,depth,mag,place',
    'a,2024-01-01T00:00:00.000Z,3,59.999,5,4.8,Sample',
    'b,2024-01-02T00:00:00.000Z,3,60.001,5,4.8,Sample',
  ].join('\n'))
  const [west, east] = evaluationRows(catalog, grid)
  assert.equal(west.cell, east.cell)
  assert.ok(grid.lon[west.cell] > 60)
  assert.deepEqual([west.sector, east.sector], [4, 4])
})

test('an empty warmup still allows thinning, and an excluded predecessor can exclude the next event', () => {
  const catalog = Buffer.from([
    'id,time,latitude,longitude,depth,mag,place',
    'a,2024-01-01T00:00:00.000Z,0,0,5,4.8,Sample',
    'b,2024-01-29T00:00:00.000Z,0,0,5,4.8,Sample',
    'c,2024-02-25T00:00:00.000Z,0,0,5,4.8,Sample',
    'd,2024-02-26T00:00:00.000Z,0,0.9,5,4.8,Sample',
  ].join('\n'))
  const rows = evaluationRows(catalog, grid)
  assert.deepEqual(rows.map((r) => r.independent), [true, false, false, true])
})

test('every required slice and at least four area wins are necessary for each matched control', () => {
  const sample = () => ({
    maps: Object.fromEntries([...order, 'activity'].map((name) => [
      name, { hits: Array(5).fill(name === 'real' ? 2 : 1), realGain: 0.1 },
    ])),
  })
  const quick = {
    pooled: sample(), years: { 2024: sample(), 2025: sample() },
    firstPerMonth: sample(), withoutTen: sample(), independent: sample(),
    omitSector: Array.from({ length: 6 }, sample),
  }
  quick.independent.maps.fixed.realGain = -1
  quick.pooled.maps.activity.realGain = -1
  quick.pooled.maps.shuffle2.realGain = -1
  quick.pooled.maps.fixed.hits[0] = 2
  assert.equal(consistencyChecks(quick).consistentWin, true)
  quick.pooled.maps.fixed.hits[1] = 2
  assert.equal(consistencyChecks(quick).consistentWin, false)
  quick.pooled.maps.fixed.hits[1] = 1
  for (const slice of [quick.pooled, ...Object.values(quick.years), quick.firstPerMonth, quick.withoutTen, ...quick.omitSector]) {
    slice.maps.history.hits[2] = 2
    assert.equal(consistencyChecks(quick).consistentWin, false)
    slice.maps.history.hits[2] = 1
    slice.maps.fixed.realGain = 0
    assert.equal(consistencyChecks(quick).consistentWin, false)
    slice.maps.fixed.realGain = 0.1
  }
  assert.equal(consistencyChecks(quick).consistentWin, true)
})

test('quick scores agree with three paired replays and retain the sensitivity and shuffle comparisons', (t) => {
  const { root, get, references } = fixture(t)
  replayRobust(root, true)
  references()
  replayRobust(root)
  const report = get(results + 'score.json')
  const { pooled, years, firstPerMonth, withoutTen, independent, omitSector } = report.quick
  assert.equal(report.consistentWin, true)
  assert.equal(report.consistency.shuffle7.pass, false)
  assert.deepEqual(report.shuffles.hits, { min: 0, median: 1, max: 8, beatenByReal: 8, tiedWithReal: 1 })
  assert.equal(report.shuffles.gain.tiedWithReal, 1)
  assert.deepEqual(pooled.maps.shuffle8.hits, [1, 4, 5, 6, 7])
  assert.deepEqual([pooled.events, firstPerMonth.events, withoutTen.events], [8, 6, 6])
  assert.deepEqual(omitSector.map((slice) => slice.events), [7, 5, 7, 7, 7, 7])
  assert.equal(independent.events, 5)
  assert.deepEqual(order.slice(3, 9).map((name) => independent.maps[name].hits[2]), [0, 2, 1, 0, 1, 1])
  for (const [key, name] of [['againstHistory', 'history'], ['againstConstantDepth', 'fixed'], ['againstActivity', 'activity']]) {
    const paired = report[key]
    assert.equal(paired.bootstrap.draws, 2000)
    assert.equal(paired.bootstrap.hitRateInterval.length, 2)
    for (const [s, p] of [
      [pooled, paired], [years[2024], paired.years[2024]], [years[2025], paired.years[2025]],
      [firstPerMonth, paired.firstPerMonth], [withoutTen, paired.withoutTen],
    ]) {
      assert.deepEqual([s.events, s.maps.real.hits[2], s.maps[name].hits[2]], [p.events, p.hits, p.historyHits])
      assert.equal(s.maps[name].realGain, p.gain)
      assert.ok(Math.abs(s.maps.real.gain - s.maps[name].gain - p.gain) < 1e-12)
    }
  }
})
