// Use a disposable tree with synthetic maps, source files and observations.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import test from 'node:test'
import { replayNetwork } from '../scripts/score-network.mjs'
import { Cells } from '../src/outlook.ts'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const model = {
  bands: 240,
  area: 0.05,
  minimum: 4.8,
  issue: 2024,
  through: 2025,
  trainingThrough: 2015,
  validationThrough: 2023,
  trainingTargetsAtIssue: 0,
  order: ['trained', 'fixed', 'local', 'activity', 'incremental', 'history'],
}
const grid = new Cells(model.bands)
const dir = 'research/footprint/network/'
const src = 'research/footprint/src/'
const sources = ['network', 'connections', 'direct', 'trust', 'discovery', 'layers', 'main']
const data = 'public/data/'

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'atlas-network-'))
  t.after(() => rmSync(root, { recursive: true, force: true }))
  const put = (path, value) => {
    const name = join(root, path)
    mkdirSync(dirname(name), { recursive: true })
    writeFileSync(name, Buffer.isBuffer(value) ? value : JSON.stringify(value))
  }
  const get = (path) => JSON.parse(readFileSync(join(root, path)))
  // One uniquely favored cell per map. The test events are outside the
  // low-index tie break among the remaining cells.
  const indices = [8000, 16000, 24000, 32000, 40000, 48000, 56000, 64000]
  const maps = indices.map((cell) => {
    const bytes = Buffer.alloc(4 * grid.n)
    for (let i = 0; i < grid.n; i++) bytes.writeFloatLE((i === cell ? 2 : 1) / (grid.n + 1), 4 * i)
    return bytes
  })
  const bytes = Buffer.concat(maps.slice(0, model.order.length))
  put(dir + 'network.bin', bytes)
  put(dir + 'network-model.json', model)
  for (const name of sources) put(src + name + '.rs', Buffer.from('// ' + name))

  function references() {
    const events = indices.flatMap((cell, k) =>
      Array.from(
        { length: k + 1 },
        (_, j) =>
          `e${cell}-${j},${2024 + (j % 2)}-07-01T00:00:00.000Z,${grid.lat[cell]},${grid.lon[cell]},${j ? 10 : 20},5,Sample`,
      ),
    )
    const catalog = Buffer.from(['id,time,latitude,longitude,depth,mag,place', ...events].join('\n') + '\n')
    const score = (a, b) => ({
      bands: model.bands,
      cells: grid.n,
      selected: Math.ceil(model.area * grid.n),
      area: model.area,
      catalogSha256: sha(catalog),
      mapSha256: sha(Buffer.concat([a, b])),
    })
    const [old, , , , , history, adaptive, adaptiveFixed] = maps
    const trust = Buffer.concat([adaptive, adaptiveFixed, Buffer.alloc(4 * grid.n)])
    put(data + 'trust.bin', trust)
    put(data + 'trust-score.json', {
      mapsSha256: sha(trust),
      againstHistory: score(adaptive, history),
      againstConstantDepth: score(adaptive, adaptiveFixed),
    })
    put(data + 'footprint.bin', Buffer.concat([old, history]))
    put(data + 'footprint-score.json', score(old, history))
    put('data/catalog.csv', catalog)
  }
  return { root, bytes, put, get, references }
}

test('freeze needs no outcomes, cannot overwrite a lock and detects changes before opening references', (t) => {
  const { root, bytes, put, get } = fixture(t)
  replayNetwork(root, true)
  assert.equal(get(dir + 'network-lock.json').mapsSha256, sha(bytes))
  assert.throws(() => replayNetwork(root, true), { code: 'EEXIST' })
  for (const path of [dir + 'network-model.json', dir + 'network.bin', ...sources.map((name) => src + name + '.rs')]) {
    const saved = readFileSync(join(root, path))
    put(path, Buffer.concat([saved, Buffer.from(' ')]))
    assert.throws(() => replayNetwork(root), /changed since the freeze/)
    put(path, saved)
  }
  assert.ok(!existsSync(join(root, dir + 'network-score.json')))
})

test('freeze rejects target leakage, incorrect map order and malformed probabilities', (t) => {
  const { root, put, bytes } = fixture(t)
  for (const change of [{ trainingTargetsAtIssue: 1 }, { validationThrough: 2024 }, { order: model.order.toReversed() }]) {
    put(dir + 'network-model.json', { ...model, ...change })
    assert.throws(() => replayNetwork(root, true), /time split/)
  }
  put(dir + 'network-model.json', model)
  put(dir + 'network.bin', bytes.subarray(4))
  assert.throws(() => replayNetwork(root, true), /Incomplete/)
  bytes.writeFloatLE(NaN, 0)
  put(dir + 'network.bin', bytes)
  assert.throws(() => replayNetwork(root, true), /Invalid probability/)
})

test('the catalog, adaptive comparisons and unmodified history must match the recorded references', (t) => {
  const { root, put, get, references } = fixture(t)
  replayNetwork(root, true)
  references()
  put('data/catalog.csv', Buffer.from('changed'))
  assert.throws(() => replayNetwork(root), /catalog/)
  references()
  const record = get(data + 'trust-score.json')
  record.againstHistory.mapSha256 = record.againstConstantDepth.mapSha256
  put(data + 'trust-score.json', record)
  assert.throws(() => replayNetwork(root), /reference maps/)
  put(data + 'footprint.bin', Buffer.alloc(8 * grid.n))
  assert.throws(() => replayNetwork(root), /history map/)
})

test('the ten paired comparisons preserve map order and use the same observations', (t) => {
  const { root, get, references } = fixture(t)
  replayNetwork(root, true)
  references()
  replayNetwork(root)
  const report = get(dir + 'network-score.json')
  for (const [key, left, right] of [
    ['againstHistory', 1, 6],
    ['againstConstantDepth', 1, 2],
    ['againstLocal', 1, 3],
    ['againstActivity', 1, 4],
    ['againstTrust', 1, 7],
    ['againstTrustDepth', 1, 8],
    ['constantAgainstHistory', 2, 6],
    ['activityAgainstHistory', 4, 6],
    ['incrementalAgainstHistory', 5, 6],
    ['incrementalAgainstConstantDepth', 5, 2],
  ]) {
    const s = report[key]
    assert.equal(s.catalogSha256, report.catalogSha256)
    assert.deepEqual([s.events, s.hits, s.historyHits, s.withoutTen.events], [36, left, right, 8])
    assert.ok(Math.abs(s.gain - ((left - right) * Math.LN2) / 36) < 1e-12)
    assert.equal(s.bootstrap.hitRateInterval.length, 2)
  }
})
