import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { small, smallStride } from '../src/novel-small.ts'
import { select } from '../scripts/novel-small.mjs'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const json = (path) => JSON.parse(read(path))
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex')
const binary = read('public/data/novel-small.bin')
const bytes = binary.buffer.slice(binary.byteOffset, binary.byteOffset + binary.byteLength)

test('depth-free small earthquake archive matches the USGS records and excludes target times', () => {
  const meta = json('public/data/novel-small.json')
  const inputs = meta.inputsSha256
  const catalog = read('data/catalog.csv')
  assert.equal(inputs['data/catalog.csv'], digest(catalog))
  assert.equal(inputs['.cache/footprint/history.csv'], json('data/footprint-history.meta.json').sha256)
  const ledger = json('data/sources.json').comcat_full.files
  for (const year of [2024, 2025])
    for (let q = 1; q <= 4; q++) {
      const file = 'm40_' + year + 'q' + q + '.csv'
      assert.equal(inputs['.cache/sources/comcat_full/' + file], ledger[file].sha256)
    }
  assert.equal(Object.keys(inputs).length, 10)
  assert.equal(digest(binary), meta.sha256)
  const events = small(bytes)
  assert.equal(binary.length, events.length * smallStride)
  assert.equal(events.length, meta.events)
  assert.equal(new Set(events.map((e) => e.id)).size, events.length)
  const targets = new Set(catalog.toString().trim().split('\n').slice(1).map((line) => Date.parse(line.split(',', 2)[1])))
  assert(events.every((e) => !targets.has(e.time) && !('depth' in e)))
  assert.deepEqual(meta.annual, { 2023: 13074, 2024: 11497, 2025: 14597 })
  for (const [year, count] of Object.entries(meta.annual))
    assert.equal(events.filter((e) => new Date(e.time).getUTCFullYear() === Number(year)).length, count)
  assert.equal(new Date(events[0].time).toISOString(), meta.first)
  assert.equal(new Date(events.at(-1).time).toISOString(), meta.last)
  const first = events.find((e) => e.time >= Date.UTC(2024, 0))
  assert.equal(first.time, Date.parse('2024-01-01T00:37:09.096Z'))
  assert.equal(first.lat, Math.fround(17.6625))
  assert.equal(first.lon, Math.fround(145.4596))
  assert.equal(first.mag, Math.fround(4.7))
})

test('small archive selection excludes target IDs and exact timestamps, preserving M4.75', () => {
  const row = (id, time, mag) => ({ id, time, mag })
  const choices = [
    row('same', 4, 4.2), row('simultaneous', 1, 4.1), row('duplicate', 3, 4.75),
    row('duplicate', 5, 4.1), row('lower', 2, 4), row('upper', 6, 4.8), row('below', 7, 3.99),
  ]
  assert.deepEqual(select([row('same', 1, 5)], choices), [choices[4], choices[2]])
})

test('small archive rejects a truncated, unordered, out-of-range or nonfinite record', () => {
  assert.throws(() => small(bytes.slice(0, -smallStride)), /Incomplete/)
  const corrupted = bytes.slice(0)
  const view = new DataView(corrupted)
  for (const [offset, value] of [
    [0, Date.UTC(2023, 0) - 1], [0, Date.UTC(2026, 0)], [0, 0.5 + Date.UTC(2023, 0)],
    [smallStride, view.getFloat64(0, true)], [8, NaN], [8, 91], [12, -181], [16, 3.9], [16, 4.8],
  ]) {
    new Uint8Array(corrupted, 0, smallStride * 2).set(new Uint8Array(bytes, 0, smallStride * 2))
    if (offset % smallStride === 0) view.setFloat64(offset, value, true)
    else view.setFloat32(offset, value, true)
    assert.throws(() => small(corrupted), /Invalid/)
  }
})
