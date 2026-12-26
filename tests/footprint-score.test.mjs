// Synthetic maps and records only. Importing the script never opens a catalog.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import test from 'node:test'
import { blockIndex, scoreFootprint } from '../scripts/score-footprint.mjs'
import { Cells } from '../src/outlook.ts'

const model = { bands: 5, area: 0.05 }
const cells = new Cells(model.bands)
const [a, b, c, d] = [7, 8, 9, 10]
const close = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1e-8)
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')

// Area 5% on 32 cells selects two. Cell d ties for second but loses by
// index in each map. Cell b earns ln(2), c loses ln(2), all others tie.
function maps() {
  const bytes = Buffer.alloc(8 * cells.n + 1).subarray(1)
  for (let k = 0; k < 2; k++) {
    const weight = new Array(cells.n).fill(1)
    weight[a] = 20
    weight[b] = k ? 5 : 10
    weight[c] = k ? 10 : 5
    weight[d] = 10
    const sum = weight.reduce((x, y) => x + y)
    weight.forEach((v, i) => bytes.writeFloatLE(v / sum, 4 * (k * cells.n + i)))
  }
  return bytes
}

const header = 'id,time,latitude,longitude,depth,mag,place'
const catalog = (entries) =>
  [
    header,
    ...entries.map(
      ([cell, date, depth, mag = 4.8], i) =>
        `id${i},${date}T00:00:00.000Z,${cells.lat[cell]},${cells.lon[cell]},${depth},${mag},"Near Town, Land"`,
    ),
  ].join('\n') + '\n'

test('one paired score counts all eligible events and fixes both maps for every subset', () => {
  const data =
    catalog([
      [b, '2024-01-02', 11],
      [b, '2024-01-01', 10],
      [b, '2024-02-01', 12],
      [c, '2024-03-31', 60],
      [d, '2024-04-01', 10],
      [b, '2025-01-01', 10.1],
      [a, '2025-12-31', 11, 7],
      [c, '2023-12-31', 11],
      [d, '2024-01-01', 10, 4.7],
    ]) + 'unused,2026-01-01T00:00:00.000Z,discard before parsing measurements\n'
  const bytes = maps(),
    csv = Buffer.from(data)
  const result = scoreFootprint(model, bytes, csv)
  assert.equal(result.cells, 32)
  assert.equal(result.selected, 2)
  close(result.mass, 30 / 73)
  close(result.historyMass, 30 / 73)
  assert.deepEqual([result.events, result.hits, result.misses, result.empty], [7, 5, 2, 0])
  assert.deepEqual([result.historyHits, result.geometryOnly, result.historyOnly], [2, 4, 1])
  close(result.gain, (3 * Math.LN2) / 7)
  const { 2024: early, 2025: late } = result.years
  assert.deepEqual([early.events, early.hits, early.empty, early.historyEmpty], [5, 3, 1, 1])
  assert.deepEqual([late.events, late.hits, late.empty, late.historyEmpty], [2, 2, 0, 1])
  assert.equal(result.firstPerMonth.events, 6)
  close(result.firstPerMonth.gain, (2 * Math.LN2) / 6)
  assert.equal(result.withoutTen.events, 5)
  close(result.withoutTen.gain, (2 * Math.LN2) / 5)
  assert.equal(result.catalogSha256, sha(csv))
  assert.equal(result.mapSha256, sha(bytes))
  assert.equal(result.bootstrap.draws, 2000)
  assert.equal(result.bootstrap.blocks, 36 * 72 * 8)
  const [low, high] = result.bootstrap.interval
  assert.ok(low < result.gain && result.gain < high)
  assert.deepEqual(scoreFootprint(model, bytes, csv), result)
})

test('bootstrap blocks follow UTC quarters, the poles and longitude wrapping', () => {
  assert.equal(blockIndex(-90, 180, 0), 0)
  assert.equal(blockIndex(90, 179.99, 23), 36 * 72 * 8 - 1)
  assert.equal(blockIndex(-5, -180, 0), blockIndex(-0.01, 180, 2))
  assert.notEqual(blockIndex(10, 175, 2), blockIndex(10, 175, 3))
  assert.notEqual(blockIndex(10, 175, 2), blockIndex(10, 175, 14))
  assert.notEqual(blockIndex(9.9, 175, 0), blockIndex(10, 175, 0))
})

test('scoring rejects invalid maps before handling any events', () => {
  assert.throws(() => scoreFootprint(model, maps().subarray(4), ''), /two float32 maps/)
  for (const value of [0, -1, Infinity, NaN, 0.99]) {
    const bytes = maps()
    bytes.writeFloatLE(value, 4 * cells.n)
    assert.throws(() => scoreFootprint(model, bytes, ''), /positive normalized/)
  }
  assert.throws(() => scoreFootprint(model, maps(), header), /No M4.8/)
})
