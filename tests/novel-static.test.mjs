import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { staticFirst } from '../scripts/novel-static.mjs'
import { day, reports } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url), 'utf8')

test('the static supplement preserves the old first-event sample without reranking any map', () => {
  const seen = new Set()
  const grid = new Cells(240)
  const rows = reports(read('data/catalog.csv'))
    .filter((r) => r.time >= Date.UTC(2024, 0) / day && r.time < Date.UTC(2026, 0) / day)
    .sort((a, b) => a.time - b.time || a.id.localeCompare(b.id))
    .map((r) => {
      const time = Math.round(r.time * day)
      const cell = grid.index(r.lat, r.lon)
      const d = new Date(time)
      const key = [d.getUTCFullYear(), d.getUTCMonth(), cell].join('/')
      const first = !seen.has(key)
      seen.add(key)
      return { id: r.id, time, cell, first }
    })
  const result = staticFirst(rows)
  assert.equal(Object.keys(result).length, 115)
  const old = JSON.parse(read('public/data/response-score.json')).static
  for (const k of Object.keys(old.models)) assert(Object.hasOwn(result, k))
  const s = JSON.parse(read('research/boundary/results/score.json')).static
  const b = s.firstPerMonth.models.real
  assert.deepEqual(result['boundary.real'], { hits: b.hits[s.areas.indexOf(0.05)], log: b.meanLog })
  assert.equal(result.starting.hits, 3674)
  assert.equal(result.stable.hits, 3664)
  assert(!Object.keys(result).some((k) => k.toLowerCase().includes('shuffle')))
  assert.throws(() => staticFirst(rows.slice(1)))
  assert.throws(() => staticFirst([{ ...rows[0], first: false }, ...rows.slice(1)]))
})
