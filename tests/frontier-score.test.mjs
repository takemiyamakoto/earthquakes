import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { constants, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'
import { replayFrontier, scoreFrontier } from '../scripts/score-frontier.mjs'
import { scoreFootprint } from '../scripts/score-footprint.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const file = (path) => new URL('../' + path, import.meta.url)
const read = (path) => readFileSync(file(path))
const data = 'public/data/'
const src = 'research/footprint/src/'
const network = 'research/footprint/network/network'
const model = {
  bands: 240,
  area: 0.05,
  issue: 2024,
  through: 2025,
  minimum: 4.8,
  trainingThrough: 2015,
  validationThrough: 2023,
  trainingTargetsAtIssue: 0,
  order: ['frontier', 'fixed', 'noGeometry', 'initial'],
}
const grid = new Cells(model.bands)
const width = 4 * grid.n

function map(a = 1, b = 1) {
  const bytes = Buffer.alloc(width)
  const first = grid.index(0, 180),
    second = grid.index(0, 0)
  for (let i = 0; i < grid.n; i++)
    bytes.writeFloatLE((i === first ? a : i === second ? b : 1) / (grid.n - 2 + a + b), 4 * i)
  return bytes
}

// Stage issued forecasts and source files only. The sandbox contains
// neither a replay catalog nor any earlier score files.
function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'atlas-frontier-'))
  t.after(() => rmSync(root, { recursive: true, force: true }))
  function path(name) {
    const result = join(root, name)
    mkdirSync(dirname(result), { recursive: true })
    return result
  }
  const put = (name, bytes) => writeFileSync(path(name), bytes)
  function copy(name) {
    copyFileSync(file(name), path(name), constants.COPYFILE_FICLONE)
  }
  for (const name of [
    'data/catalog.meta.json',
    'scripts/frontier-prepare.mjs',
    'scripts/score-mixture.mjs',
    'scripts/score-robust.mjs',
    'scripts/score-footprint.mjs',
    'src/catalog.ts',
    'src/feed.ts',
    'src/outlook.ts',
    network + '.bin',
    'research/robust/results/lock.json',
    'research/robust/results/maps.bin',
    'research/conditional/results/freeze.json',
    'research/conditional/results/maps.bin',
    'research/conditional/results/model.json',
    ...['mixture', 'density', 'trust', 'direct', 'footprint', 'discovery'].map((k) => data + k + '.bin'),
  ])
    copy(name)
  for (const name of [data + 'mixture-lock.json', data + 'density-lock.json', network + '-lock.json']) {
    copy(name)
    const base = name.startsWith(network) ? src : src + 'bin/'
    for (const key of Object.keys(JSON.parse(read(name)).sourceSha256)) copy(base + key)
  }
  put(src + 'bin/frontier.rs', '// candidate')
  put(src + 'bin/frontier/prepare.inc.rs', '// preparation')
  const maps = Buffer.concat([map(4, 2), map(), map(1, 3), map(2)])
  const details = Buffer.concat([read(network + '.bin').subarray(4 * width, 5 * width), maps.subarray(width)])
  put(data + 'frontier-model.json', JSON.stringify(model))
  put(data + 'frontier.bin', maps)
  put(data + 'frontier-details.bin', details)
  return { root, put, path, maps, details }
}

test('frontier freezes before observation access and detects changes to maps, details, code and controls', (t) => {
  const { root, put, path } = fixture(t)
  replayFrontier(root, true)
  assert.throws(() => replayFrontier(root, true), { code: 'EEXIST' })
  for (const name of [
    data + 'frontier-model.json',
    data + 'frontier.bin',
    data + 'frontier-details.bin',
    src + 'bin/frontier.rs',
    src + 'bin/frontier/prepare.inc.rs',
    'scripts/frontier-prepare.mjs',
    'scripts/score-footprint.mjs',
    data + 'direct.bin',
  ]) {
    const before = readFileSync(path(name))
    put(name, 'changed')
    assert.throws(() => replayFrontier(root), /changed since the freeze/)
    put(name, before)
  }
  put(src + 'bin/mixture/rolling.rs', 'changed')
  assert.throws(() => replayFrontier(root), /Changed training dependencies/)
})

test('frontier rejects outcomes at issue, reordered controls and invalid or mismatched maps', (t) => {
  const { root, put, maps, details } = fixture(t)
  for (const change of [
    { trainingTargetsAtIssue: 1 },
    { validationThrough: 2024 },
    { order: model.order.toReversed() },
  ]) {
    put(data + 'frontier-model.json', JSON.stringify({ ...model, ...change }))
    assert.throws(() => replayFrontier(root, true), /Unexpected frontier forecast/)
  }
  put(data + 'frontier-model.json', JSON.stringify(model))
  const bad = Buffer.from(maps)
  put(data + 'frontier.bin', maps.subarray(4))
  assert.throws(() => replayFrontier(root, true), /Incomplete probability maps/)
  for (const value of [NaN, 0, -1, Infinity, 1]) {
    bad.writeFloatLE(value, width)
    put(data + 'frontier.bin', bad)
    assert.throws(() => replayFrontier(root, true), /Invalid probability|Unnormalized map/)
  }
  put(data + 'frontier.bin', maps)
  put(data + 'frontier-details.bin', maps)
  assert.throws(() => replayFrontier(root, true), /Network incremental disagree/)
  details.writeFloatLE(0, 3 * width)
  put(data + 'frontier-details.bin', details)
  assert.throws(() => replayFrontier(root, true), /Invalid probability in rank/)
})

test('frontier retains the original paired scoring rule and separates hit, log and placebo leaders', () => {
  const csv = [
    'id,time,latitude,longitude,depth,mag,place',
    'a,2024-01-01T01:00:00.000Z,0,180,10,5,Fixture',
    'b,2024-01-01T02:00:00.000Z,0,-180,20,5,Fixture',
    'c,2025-03-31T23:59:59.000Z,0,0,30,4.8,Fixture',
    'd,2025-04-01T00:00:00.000Z,0,1,30,4.7,Fixture',
  ].join('\n')
  const frontier = map(4, 2),
    incremental = map(2, 2)
  const result = scoreFrontier(
    {
      frontier,
      incremental,
      depthOnly: map(100),
      mixture: map(),
      fixed: frontier,
      shuffle1: map(),
      conditionalShuffle01: map(100, 100),
    },
    csv,
  )
  const pair = result.comparisons.incremental
  const original = scoreFootprint(model, Buffer.concat([frontier, incremental]), csv, true)
  assert.deepEqual(pair.bootstrap, original.bootstrap)
  for (const key of ['events', 'hits', 'historyHits', 'gain', 'mapSha256'])
    assert.equal(pair[key], original[key])
  assert.equal(pair.firstPerMonth.events, 2)
  assert.equal(pair.uniqueCells.events, 2)
  assert.equal(pair.independent.events, 2)
  assert.equal(pair.withoutTen.events, 2)
  assert.equal(pair.withoutAmorgos.events, 3)
  assert.equal(result.comparisons.mixture.historyHits, 0)
  assert.equal(result.comparisons.mixture.beatsBoth, true)
  assert.equal(result.allBeaten, false)
  assert.deepEqual(result.groups.baselines.mostHits, ['incremental'])
  assert.deepEqual(result.groups.baselines.bestLog, ['depthOnly'])
  assert.deepEqual(result.groups.all.bestLog, ['conditionalShuffle01'])
  assert.equal(result.groups.regular.count, 4)
  assert.equal(result.groups.baselines.wins, 1)
  assert.equal(result.groups.ablations.wins, 0)
  assert.equal(result.groups.robustShuffles.wins, 1)
  assert.equal(result.groups.conditionalShuffles.wins, 0)
  assert.deepEqual(result.comparisons.fixed.bootstrap.hitRateInterval, [0, 0])
})

test('the published frontier report covers every distinct static comparator with the frozen bytes', () => {
  const record = JSON.parse(read(data + 'frontier-score.json'))
  const lock = JSON.parse(read(data + 'frontier-lock.json'))
  const maps = read(data + 'frontier.bin')
  for (const key of Object.keys(lock)) assert.deepEqual(record[key], lock[key])
  assert.equal(lock.catalogSha256, sha(read('data/catalog.csv')))
  assert.equal(lock.mapsSha256, sha(maps))
  assert.equal(lock.modelSha256, sha(read(data + 'frontier-model.json')))
  assert.equal(lock.detailsSha256, sha(read(data + 'frontier-details.bin')))
  assert.equal(lock.scorerSha256, sha(read('scripts/score-frontier.mjs')))
  for (const [key, digest] of Object.entries(lock.sourceSha256))
    assert.equal(sha(read(src + 'bin/' + key)), digest)
  for (const [key, digest] of Object.entries({ ...lock.dependencySha256, ...lock.priorSha256 }))
    assert.equal(sha(read(key)), digest)
  const groups = record.groups
  assert.equal(groups.regular.count, 36)
  assert.equal(groups.baselines.count, 33)
  assert.equal(groups.ablations.count, 3)
  assert.equal(groups.robustShuffles.count, 9)
  assert.equal(groups.conditionalShuffles.count, 99)
  assert.equal(groups.all.count, 144)
  assert.deepEqual(record.aliases, { conditionalBase: 'conditionalFixed' })
  const pairs = record.comparisons
  assert.equal(Object.keys(pairs).length, groups.all.count)
  const hashes = new Set()
  for (const [path, digest] of Object.entries(lock.priorSha256)) {
    if (!path.endsWith('.bin')) continue
    const old = read(path)
    assert.equal(sha(old), digest)
    const size = path === data + 'trust.bin' ? 2 * width : old.length
    for (let j = 0; j < size; j += width)
      hashes.add(sha(Buffer.concat([maps.subarray(0, width), old.subarray(j, j + width)])))
  }
  assert.equal(hashes.size, 141)
  for (const [name, pair] of Object.entries(pairs)) {
    const i = model.order.indexOf(name)
    if (i > 0)
      assert.equal(
        pair.mapSha256,
        sha(Buffer.concat([maps.subarray(0, width), maps.subarray(i * width, (i + 1) * width)])),
      )
    else assert.ok(hashes.delete(pair.mapSha256), name)
    assert.equal(pair.catalogSha256, record.catalogSha256)
    assert.equal(pair.events, pairs.history.events)
    assert.equal(pair.hits, pairs.history.hits)
    assert.equal(pair.hits - pair.historyHits, pair.geometryOnly - pair.historyOnly)
    assert.equal(pair.beatsBoth, pair.hits > pair.historyHits && pair.gain > 0)
    assert.equal(
      pair.positiveIntervals,
      pair.bootstrap.interval[0] > 0 && pair.bootstrap.hitRateInterval[0] > 0,
    )
  }
  assert.equal(hashes.size, 0)
  assert.deepEqual(
    record.failed,
    Object.keys(pairs).filter((k) => !pairs[k].beatsBoth),
  )
  assert.equal(record.allBeaten, record.failed.length === 0)
  assert.equal(record.allPositiveIntervals, groups.all.positiveIntervals === groups.all.count)
})
