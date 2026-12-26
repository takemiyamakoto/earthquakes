import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import test from 'node:test'
import { decode } from '../src/footprint.ts'
import { Cells } from '../src/outlook.ts'
import { parseCatalog, prepare } from '../src/catalog.ts'

const read = (name) => readFileSync(new URL('../' + name, import.meta.url))
const study = (name) => JSON.parse(read('public/data/' + name + '.json'))
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex')

test('rolling training stops before the scoring period and Makoto uses geometry in the learned folds', () => {
  const m = study('footprint-model'),
    atlas = study('structures')
  assert.equal(m.issue, 2024)
  assert.equal(m.through, 2025)
  assert.equal(m.minimum, 4.8)
  assert.equal(m.area, 0.05)
  assert.deepEqual(
    m.windows.map((w) => w.issue),
    Array.from({ length: 15 }, (_, i) => 1996 + i * 2),
  )
  const final = m.windows.at(-1)
  assert.equal(final.trainingTargets, 0)
  assert.equal(final.depths, atlas.fit.events)
  assert.equal(final.components, atlas.patches.length)
  assert.equal(m.locations, 505197)
  assert.equal(m.ancient, 2546)
  assert.deepEqual(m.reference.columns, [0, 1, 2, 3, 4, 5, 6])
  assert.deepEqual(m.geometry.columns.slice(7), [7, 8, 9, 10])
  assert.ok(m.geometry.creases.some((c) => c.weight !== 0 && c.axes.some(([i]) => i >= 7)))
})

test('the exact published maps yield the same hits, misses, changes, empty cells and paired gain in the browser', () => {
  const score = study('footprint-score'),
    bytes = read('public/data/footprint.bin'),
    csv = read('data/catalog.csv')
  assert.equal(digest(csv), score.catalogSha256)
  assert.equal(digest(bytes), score.mapSha256)
  const nodes = study('model').nodes
  prepare(nodes)
  const events = parseCatalog(csv.toString(), nodes).filter((e) => e.time >= '2024' && e.time < '2026')
  assert.equal(events.length, score.events)
  const cells = new Cells(score.bands)
  assert.equal(score.cells, cells.n)
  const buffer = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength)
  const g = decode(cells, buffer, score.selected, events)
  const h = decode(cells, buffer, score.selected, events, cells.n)
  const tally = (a, b) => events.filter((e) => g.layer.outcomes.get(e) === a && h.layer.outcomes.get(e) === b).length
  assert.equal(tally(true, false), score.geometryOnly)
  assert.equal(tally(false, true), score.historyOnly)
  assert.equal(tally(true, true) + score.geometryOnly, score.hits)
  assert.equal(tally(true, true) + score.historyOnly, score.historyHits)
  assert.equal(tally(false, false) + score.historyOnly, score.misses)
  const cell = (e) => cells.index(e.lat, e.lon)
  const used = new Set(events.filter((e) => g.layer.outcomes.get(e)).map(cell))
  assert.equal(g.layer.selected.reduce((a, b) => a + b, 0) - used.size, score.empty)
  const gain =
    events.map(cell).reduce((sum, i) => sum + Math.log(g.probability[i] / h.probability[i]), 0) / events.length
  assert.ok(Math.abs(score.gain - gain) < 1e-12)
  assert.throws(() => decode(cells, buffer.slice(0, -4), score.selected, events), /Unexpected forecast grid/)
})
