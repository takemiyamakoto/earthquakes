import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import test from 'node:test'
import { replayDensity } from '../scripts/score-density.mjs'
import { Cells } from '../src/outlook.ts'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const data = 'public/data/'
const bin = 'research/footprint/src/bin/'
const network = 'research/footprint/network/'
const model = {
  bands: 240,
  area: 0.05,
  issue: 2024,
  through: 2025,
  minimum: 4.8,
  trainingThrough: 2015,
  validationThrough: 2023,
  trainingTargetsAtIssue: 0,
  order: ['trained', 'fixed', 'activity', 'history', 'depthOnly'],
}
const n = new Cells(model.bands).n

// No results, reference maps or catalog in the temporary tree.
function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'atlas-density-'))
  t.after(() => rmSync(root, { recursive: true, force: true }))
  const put = (path, bytes) => {
    mkdirSync(dirname(join(root, path)), { recursive: true })
    writeFileSync(join(root, path), bytes)
  }
  const maps = Buffer.alloc(20 * n)
  for (let j = 0; j < maps.length; j += 4) maps.writeFloatLE(1 / n, j)
  put(data + 'density.bin', maps)
  put(data + 'density-model.json', JSON.stringify(model))
  put(bin + 'density.rs', 'mod density;')
  put(bin + 'density/mod.rs', '// model')
  put(network + 'network-lock.json', '{}')
  return { root, maps, put }
}

test('density locks once before accessing outcomes and checks all inputs before replay', (t) => {
  const { root, put } = fixture(t)
  replayDensity(root, true)
  assert.throws(() => replayDensity(root, true), { code: 'EEXIST' })
  for (const path of [
    data + 'density-model.json',
    data + 'density.bin',
    bin + 'density.rs',
    bin + 'density/mod.rs',
    network + 'network-lock.json',
  ]) {
    const saved = readFileSync(join(root, path))
    put(path, 'changed')
    assert.throws(() => replayDensity(root), /changed since the freeze/)
    put(path, saved)
  }
  put(bin + 'density/extra.rs', '// new')
  assert.throws(() => replayDensity(root), /changed since the freeze/)
})

test('density rejects future targets, reordered controls and invalid maps', (t) => {
  const { root, put, maps } = fixture(t)
  for (const change of [
    { trainingTargetsAtIssue: 1 },
    { validationThrough: 2024 },
    { order: model.order.toReversed() },
  ]) {
    put(data + 'density-model.json', JSON.stringify({ ...model, ...change }))
    assert.throws(() => replayDensity(root, true), /time split/)
  }
  put(data + 'density-model.json', JSON.stringify(model))
  put(data + 'density.bin', maps.subarray(4))
  assert.throws(() => replayDensity(root, true), /Incomplete/)
  for (const [value, error] of [
    [NaN, /Invalid probability/],
    [0, /Invalid probability/],
    [1, /Unnormalized/],
  ]) {
    maps.writeFloatLE(value, maps.length - 4)
    put(data + 'density.bin', maps)
    assert.throws(() => replayDensity(root, true), error)
  }
})

test('published density scores match the frozen maps, controls and paired differences', () => {
  const read = (name) => readFileSync(new URL('../' + name, import.meta.url))
  const maps = read(data + 'density.bin')
  const prior = read(network + 'network.bin')
  const lock = JSON.parse(read(data + 'density-lock.json'))
  const scores = JSON.parse(read(data + 'density-score.json'))
  const old = JSON.parse(read(network + 'network-score.json'))
  assert.equal(sha(maps), lock.mapsSha256)
  assert.equal(sha(read(data + 'density-model.json')), lock.modelSha256)
  assert.equal(sha(read(network + 'network-lock.json')), lock.networkLockSha256)
  for (const [file, expected] of Object.entries(lock.sourceSha256))
    assert.equal(sha(read(bin + file)), expected)
  for (const key of Object.keys(lock)) assert.deepEqual(scores[key], lock[key])
  assert.equal(sha(prior), scores.networkSha256)
  assert.equal(sha(read('data/catalog.csv')), scores.catalogSha256)
  assert.equal(scores.catalogSha256, old.catalogSha256)
  const map = (bytes, i) => bytes.subarray(i * n * 4, (i + 1) * n * 4)
  const history = map(maps, 3)
  assert.ok(history.equals(map(read(data + 'footprint.bin'), 1)))
  assert.ok(history.equals(map(prior, 5)))
  const { againstHistory: base, constantAgainstHistory: fixed, activityAgainstHistory: activity } = scores
  for (const [key, first, second, control] of [
    ['againstHistory', 0, history],
    ['constantAgainstHistory', 1, history],
    ['activityAgainstHistory', 2, history],
    ['againstConstantDepth', 0, map(maps, 1), fixed],
    ['againstActivity', 0, map(maps, 2), activity],
    ['againstDepthOnly', 0, map(maps, 4), scores.depthOnlyAgainstHistory],
    ['depthOnlyAgainstHistory', 4, history],
    ['againstNetwork', 0, map(prior, 0), old.againstHistory],
    ['againstNetworkFixed', 0, map(prior, 1), old.constantAgainstHistory],
    ['againstIncremental', 0, map(prior, 4), old.incrementalAgainstHistory],
  ]) {
    const s = scores[key]
    assert.equal(s.mapSha256, sha(Buffer.concat([map(maps, first), second])))
    assert.equal(s.catalogSha256, scores.catalogSha256)
    assert.equal(s.selected, Math.ceil(n * model.area))
    assert.equal(s.events, old.againstHistory.events)
    assert.equal(s.hits + s.misses, s.events)
    assert.equal(s.hits - s.historyHits, s.geometryOnly - s.historyOnly)
    assert.equal(s.bootstrap.hitRateInterval.length, 2)
    if (control) {
      assert.equal(s.hits, base.hits)
      assert.equal(s.historyHits, control.hits)
      assert.ok(Math.abs(s.gain - (base.gain - control.gain)) < 1e-12)
    } else assert.equal(s.historyHits, old.againstHistory.historyHits)
  }
})
