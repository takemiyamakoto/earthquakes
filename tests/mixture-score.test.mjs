import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'
import { scoreFootprint } from '../scripts/score-footprint.mjs'
import { replayMixture, scoreMixture } from '../scripts/score-mixture.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const data = 'public/data/'
const bin = 'research/footprint/src/bin/'
const model = {
  bands: 240,
  area: 0.05,
  issue: 2024,
  through: 2025,
  minimum: 4.8,
  trainingThrough: 2015,
  validationThrough: 2023,
  trainingTargetsAtIssue: 0,
  order: ['mixture', 'fixed', 'noGeometry', 'uniform', 'global'],
}
const grid = new Cells(model.bands)
const width = 4 * grid.n

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'atlas-mixture-'))
  t.after(() => rmSync(root, { recursive: true, force: true }))
  const put = (path, bytes) => {
    mkdirSync(dirname(join(root, path)), { recursive: true })
    writeFileSync(join(root, path), bytes)
  }
  const maps = Buffer.alloc(5 * width)
  for (let j = 0; j < maps.length; j += 4) maps.writeFloatLE(1 / grid.n, j)
  const weights = Buffer.alloc(3 * width)
  for (let j = 0; j < weights.length; j += 12) weights.writeFloatLE(1, j)
  put(data + 'mixture.bin', maps)
  put(data + 'mixture-model.json', JSON.stringify(model))
  put(data + 'mixture-weights.bin', weights)
  put(data + 'density-lock.json', '{}')
  put(bin + 'mixture.rs', 'mod part;')
  put(bin + 'mixture/part.rs', '// trainer')
  return { root, maps, weights, put }
}

test('mixture locks once without observations and detects changes before opening the catalog', (t) => {
  const { root, put } = fixture(t)
  replayMixture(root, true)
  assert.throws(() => replayMixture(root, true), { code: 'EEXIST' })
  for (const path of [
    data + 'mixture.bin',
    data + 'mixture-model.json',
    data + 'mixture-weights.bin',
    data + 'density-lock.json',
    bin + 'mixture.rs',
    bin + 'mixture/part.rs',
  ]) {
    const saved = readFileSync(join(root, path))
    put(path, 'changed')
    assert.throws(() => replayMixture(root), /changed since the freeze/)
    put(path, saved)
  }
  put(bin + 'mixture/added.rs', '// new')
  assert.throws(() => replayMixture(root), /changed since the freeze/)
})

test('mixture rejects future targets, invalid probabilities and malformed per-cell weights', (t) => {
  const { root, put, maps, weights } = fixture(t)
  for (const change of [
    { trainingTargetsAtIssue: 1 },
    { validationThrough: 2024 },
    { order: model.order.toReversed() },
  ]) {
    put(data + 'mixture-model.json', JSON.stringify({ ...model, ...change }))
    assert.throws(() => replayMixture(root, true), /Unexpected mixture forecast/)
  }
  put(data + 'mixture-model.json', JSON.stringify(model))
  put(data + 'mixture.bin', maps.subarray(4))
  assert.throws(() => replayMixture(root, true), /Incomplete probability maps/)
  const invalid = Buffer.from(maps)
  invalid.writeFloatLE(NaN, width)
  put(data + 'mixture.bin', invalid)
  assert.throws(() => replayMixture(root, true), /Invalid probability/)
  put(data + 'mixture.bin', maps)
  put(data + 'mixture-weights.bin', weights.subarray(4))
  assert.throws(() => replayMixture(root, true), /Incomplete mixture weights/)
  for (const value of [NaN, -0.3, 1.1, 0.5]) {
    weights.writeFloatLE(value, weights.length - 4)
    put(data + 'mixture-weights.bin', weights)
    assert.throws(() => replayMixture(root, true), /mixture weight/)
  }
})

test('mixture shared resampling exactly matches scoreFootprint, including ties, empty blocks and repeats', () => {
  const csv = [
    'id,time,latitude,longitude,depth,mag,place',
    'a,2025-02-02T04:00:00.000Z,36.6529,25.6674,10,4.8,Fixture',
    'b,2025-02-02T06:00:00.000Z,36.6529,25.6674,21,5,Fixture',
    'c,2024-01-01T00:00:00.000Z,50,180,10,5,Fixture',
    'd,2024-04-01T12:00:00.000Z,50,-180,14,5,Fixture',
    'e,2024-01-01T00:00:00.000Z,90,-179,13,5,Fixture',
    'f,2024-01-01T00:00:00.000Z,0,0,11,4.5,Fixture',
    'g,2023-12-28T00:00:00.000Z,50,180,7,5,Fixture',
    'h,2024-07-14T00:00:00.000Z,0,0,12,5,Fixture',
    'i,2025-12-31T00:00:00.000Z,1,1,9,5,Fixture',
  ].join('\n')
  const map = (cell) => {
    const bytes = Buffer.alloc(width)
    for (let i = 0; i < grid.n; i++) bytes.writeFloatLE((i === cell ? 2 : 1) / (grid.n + 1), 4 * i)
    return bytes
  }
  const mixture = map(58440),
    fixed = map(grid.index(90, -179))
  const actual = scoreMixture({ mixture, fixed, tied: mixture }, csv)
  const expected = scoreFootprint(model, Buffer.concat([mixture, fixed]), csv, true)
  const pair = actual.comparisons.fixed
  function compare(value, ref) {
    if (!ref || typeof ref !== 'object' || Array.isArray(ref)) return assert.deepEqual(value, ref)
    for (const [key, x] of Object.entries(ref)) compare(value[key], x)
  }
  compare(pair, expected)
  assert.equal(pair.amorgos.events, 2)
  assert.equal(pair.withoutAmorgos.events, 5)
  assert.equal(pair.uniqueCells.events, 5)
  assert.equal(pair.independent.events, 5)
  assert.equal(pair.beatsBoth, true)
  assert.equal(actual.allBeaten, false)
  assert.deepEqual(actual.failed, ['tied'])
  assert.deepEqual(actual.comparisons.tied.bootstrap.interval, [0, 0])
})

test('published mixture pairs use the frozen bytes and report point gains separately from intervals', () => {
  const read = (name) => readFileSync(new URL('../' + name, import.meta.url))
  const record = JSON.parse(read(data + 'mixture-score.json'))
  const lock = JSON.parse(read(data + 'mixture-lock.json'))
  const maps = read(data + 'mixture.bin')
  assert.equal(lock.mapsSha256, sha(maps))
  assert.equal(lock.modelSha256, sha(read(data + 'mixture-model.json')))
  assert.equal(lock.scorerSha256, sha(read('scripts/score-mixture.mjs')))
  assert.equal(lock.weightsSha256, sha(read(data + 'mixture-weights.bin')))
  assert.equal(lock.densityLockSha256, sha(read(data + 'density-lock.json')))
  for (const [file, expected] of Object.entries(lock.sourceSha256))
    assert.equal(sha(read(bin + file)), expected)
  for (const key of Object.keys(lock)) assert.deepEqual(record[key], lock[key])
  assert.equal(sha(read('data/catalog.csv')), record.catalogSha256)
  const pairs = record.comparisons
  assert.equal(Object.keys(pairs).length, 34)
  for (const [file, names] of [
    [data + 'mixture.bin', [null, 'fixed', 'noGeometry', 'uniform', 'global']],
    [data + 'density.bin', ['density', 'densityFixed', 'activity', 'history', 'depthOnly']],
    [
      'research/footprint/network/network.bin',
      ['network', 'networkFixed', 'networkLocal', 'networkActivity', 'incremental', 'history'],
    ],
    [
      'research/robust/results/maps.bin',
      ['robust', 'robustHistory', 'robustFixed', ...Array.from({ length: 9 }, (_, i) => 'shuffle' + (i + 1))],
    ],
    [data + 'trust.bin', ['trust', 'trustFixed']],
    [data + 'direct.bin', ['direct', 'directFixed', 'directInitial']],
    [data + 'discovery.bin', ['discovery', 'history', 'discoveryFixed']],
    [data + 'footprint.bin', ['footprint', 'history']],
  ]) {
    const bytes = read(file)
    for (const [i, name] of names.entries()) {
      if (!name) continue
      const s = pairs[name]
      assert.equal(s.catalogSha256, record.catalogSha256)
      assert.equal(
        s.mapSha256,
        sha(Buffer.concat([maps.subarray(0, width), bytes.subarray(i * width, (i + 1) * width)])),
      )
      assert.equal(s.hits, pairs.history.hits)
      assert.equal(s.events, s.amorgos.events + s.withoutAmorgos.events)
      assert.equal(s.hits - s.historyHits, s.geometryOnly - s.historyOnly)
      assert.ok(Math.abs(s.gain - (s.logScore - s.historyLogScore)) < 1e-11)
      assert.equal(s.beatsBoth, s.hits > s.historyHits && s.gain > 0)
      assert.equal(s.positiveIntervals, s.bootstrap.hitRateInterval[0] > 0 && s.bootstrap.interval[0] > 0)
    }
  }
  assert.deepEqual(
    record.failed,
    Object.keys(pairs).filter((k) => !pairs[k].beatsBoth),
  )
  assert.equal(record.allBeaten, record.failed.length === 0)
  assert.equal(
    record.allPositiveIntervals,
    Object.values(pairs).every((s) => s.positiveIntervals),
  )
})
