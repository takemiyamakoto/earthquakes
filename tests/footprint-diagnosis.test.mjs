import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { distanceToMask, originalDiagnosis } from '../scripts/footprint-diagnosis.mjs'
import { R, rad } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'

const read = (name) => JSON.parse(readFileSync(new URL('../public/data/' + name + '.json', import.meta.url)))
const close = (a, b, e = 1e-9) => assert.ok(Math.abs(a - b) < e, `${a} differs from ${b}`)

test('distance to a selected area reaches edges and corners across the dateline', () => {
  const cells = new Cells(240)
  const selected = new Uint8Array(cells.n)
  assert.throws(() => distanceToMask(cells, selected), /Empty/)
  selected[cells.index(0.1, -179.8)] = 1
  const distance = distanceToMask(cells, selected)
  assert.equal(distance({ lat: 0.1, lon: -179.8 }), 0)
  close(distance({ lat: -1, lon: -179.8 }), R * rad)
  close(distance({ lat: -1, lon: 179 }), R * Math.acos(Math.cos(rad) ** 2))
  // The nearest point on the meridian lies between the corners.
  close(distance({ lat: 0.4, lon: 179 }), R * Math.asin(Math.cos(0.4 * rad) * Math.sin(rad)))
  selected[cells.n - 1] = 1
  close(distanceToMask(cells, selected)({ lat: 90, lon: -160 }), 0)
})

test('the diagnostic partitions the original events, probabilities and gains without changing the score', () => {
  const s = read('footprint-score'),
    saved = read('footprint-diagnosis')
  const d = originalDiagnosis()
  assert.equal(saved.mapSha256, s.mapSha256)
  assert.equal(saved.catalogSha256, s.catalogSha256)
  assert.deepEqual(d.areas, saved.areas)
  assert.deepEqual(
    d.mostEventsInChangedCells.geometryOnly.map((c) => c.cell),
    saved.mostEventsInChangedCells.geometryOnly.map((c) => c.cell),
  )
  close(d.nats, saved.nats)
  const sum = (key) => Object.values(d.groups).reduce((a, g) => a + g[key], 0)
  assert.equal(sum('events'), s.events)
  assert.equal(sum('cells'), s.cells)
  assert.equal(sum('cellMonths'), s.firstPerMonth.events)
  close(sum('geometryMass'), 1, 1e-6)
  close(sum('historyMass'), 1, 1e-6)
  close(sum('contribution'), s.gain)
  close(sum('firstPerMonthNats'), s.firstPerMonth.events * s.firstPerMonth.gain)
  assert.equal(d.groups.geometryOnly.cells, d.groups.historyOnly.cells)
  assert.equal(d.groups.geometryOnly.events, s.geometryOnly)
  assert.equal(d.groups.historyOnly.events, s.historyOnly)
  assert.equal(d.caps[0].events, sum('occupied'))
  assert.equal(d.caps[0].geometryHits, s.selected - s.empty)
  assert.equal(d.caps[0].historyHits, s.selected - s.historyEmpty)
  const main = d.areas.find((r) => r.area === s.area)
  assert.deepEqual([main.geometryHits, main.historyHits], [s.hits, s.historyHits])
  assert.equal(d.proximity.geometryMisses.all.events, s.misses)
  assert.equal(d.proximity.geometryMisses.caughtByOther.events, s.historyOnly)
  assert.equal(d.proximity.historyMisses.caughtByOther.events, s.geometryOnly)
  const { top, remainingEvents, remainingGain } = d.concentration
  assert.equal(top[0].events + top[1].events + remainingEvents, s.events)
  close(top[0].nats + top[1].nats + remainingEvents * remainingGain, s.gain * s.events)
})
