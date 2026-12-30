import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { label } from '../src/ahead.ts'
import { parseCatalog } from '../src/catalog.ts'
import { displayPlace } from '../src/place.ts'
import { recent } from '../src/realtime.ts'

test('forecast circles and live events use the same spelling of Beğendik', () => {
  const place = '3 km SSE of Be?endik, Turkey'
  const spot = { lat: 37.9485, lon: 42.6601 }
  const csv = `time,latitude,longitude,mag,id,place\n2026-01-01T00:00:00Z,37.9485,42.6601,5,x,"${place}"`
  assert.equal(label(spot, [{ ...spot, place }]), 'Beğendik, Turkey')
  assert.equal(recent(csv)[0].place, '3 km SSE of Beğendik, Turkey')
  assert.equal(displayPlace('Be\uFFFDendik, Turkey'), 'Beğendik, Turkey')
})

test('only missing letters change in every bundled place label', () => {
  const csv = readFileSync(new URL('../data/catalog.csv', import.meta.url), 'utf8')
  for (const { place } of parseCatalog(csv, [])) {
    const shown = displayPlace(place)
    if (!place.includes('?')) {
      assert.equal(shown, place)
      continue
    }
    assert.equal(shown.length, place.length, place)
    for (let i = 0; i < place.length; i++) {
      if (place[i] === '?') assert.match(shown[i], /[^\x00-\x7f\uFFFD]/, place)
      else assert.equal(shown[i], place[i], place)
    }
  }
})

test('an unknown damaged name keeps the region without a misleading distance', () => {
  assert.equal(displayPlace('3 km SSE of Be?endik, Elsewhere'), 'Elsewhere')
  assert.equal(displayPlace('5 km E of T?wn'), 'Unnamed place')
  assert.equal(displayPlace('12 km E of Ōshima, Japan'), '12 km E of Ōshima, Japan')
})
