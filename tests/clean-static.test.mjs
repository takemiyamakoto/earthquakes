import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { existsSync, readFileSync } from 'node:fs'
import { test } from 'node:test'
import { staticClean, staticEligible } from '../scripts/clean-static.mjs'
import { controls, staticNames } from '../scripts/novel-controls.mjs'
import { day, reports } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const grid = new Cells(240)
const csv = read('data/catalog.csv').toString()
const exact = new Set(
  csv
    .trim()
    .split(/\r?\n/)
    .slice(1)
    .filter((r) => +r.split(',', 5)[4] === 10)
    .map((r) => r.split(',', 1)[0]),
)
const seen = new Map()
const rows = reports(csv)
  .filter((e) => e.time >= Date.UTC(2024, 0) / day && e.time < Date.UTC(2026, 0) / day)
  .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  .map((e) => {
    const time = Math.round(e.time * day)
    const d = new Date(time)
    const cell = grid.index(e.lat, e.lon)
    const key = [d.getUTCFullYear(), d.getUTCMonth(), cell].join('/')
    const first = !seen.has(key)
    if (first) seen.set(key, e.id)
    return { id: e.id, time, cell, first, ten: exact.has(e.id), initial: seen.get(key) }
  })

test('the static comparison uses original global ranks for first reports outside exactly 10 km', () => {
  const clean = rows.filter((r) => r.first && !r.ten)
  assert.equal(clean.length, 2348)
  const scores = staticClean(rows)
  assert.equal(Object.keys(scores).length, 67)
  const archive = JSON.parse(read('public/data/novel-score.json'))
  for (const name of Object.keys(scores)) assert(Object.hasOwn(archive.staticFirst, name))
  // Independent full sort, including all empty and formerly occupied cells.
  for (const [name, file, block] of [
    ['starting', 'public/data/frontier.bin', 3],
    ['stable', 'public/data/stable.bin', 0],
    ['transport.history', 'research/transport/results/maps.bin', 1],
    ['partition.real', 'research/partition/results/maps.bin', 0],
  ]) {
    const bytes = read(file)
    const p = Array.from({ length: grid.n }, (_, i) => bytes.readFloatLE((block * grid.n + i) * 4))
    const sorted = [...p.keys()].sort((i, j) => p[j] - p[i] || i - j)
    const area = new Set(sorted.slice(0, Math.ceil(grid.n * 0.05)))
    assert.deepEqual(scores[name], {
      hits: clean.filter((e) => area.has(e.cell)).length,
      log: clean.reduce((s, e) => s + Math.log(p[e.cell]), 0) / clean.length,
    })
  }
  const boundary = read('research/boundary/results/maps.bin')
  assert.deepEqual(read('research/reliability/results/maps.bin'), boundary)
  assert.deepEqual(read('research/partition/results/maps.bin'), boundary)
  assert.deepEqual(scores['boundary.real'], scores['partition.real'])
})

test('a 10 km first event cannot promote the next event to first', () => {
  const i = rows.findIndex((r) => !r.ten && exact.has(r.initial))
  assert(i >= 0 && !rows[i].first)
  assert.throws(() => staticClean(rows.with(i, { ...rows[i], first: true })), /first-event flag/)
  assert.throws(() => staticClean(rows.with(i, { ...rows[i], ten: true })), /depth flag/)
  assert.throws(() => staticClean(rows.slice(1)))
  assert.throws(() => staticClean(rows.toReversed()))
})

test('eligible static ranks and probabilities reproduce all six daily controls', () => {
  const scores = staticEligible(rows)
  assert.equal(Object.keys(scores).length, 67)
  assert.deepEqual(scores['boundary.fixed'], scores['partition.fixed'])
  // A clean checkout has the archived score, while a research checkout
  // can additionally compare with the full original daily replay.
  const digest = createHash('sha256')
    .update(JSON.stringify(staticNames.map((name) => scores[name === 'stableMuted' ? 'muted' : name])))
    .digest('hex')
  assert.equal(digest, '873aad9004bfbdcc1a0fa65264147be67c310472f805c9b6c8789f6f3e68b6fc')
  if (!existsSync('.cache/footprint/novel/controls.json')) return
  const targets = controls().filter((r) => r.first && !r.ten)
  for (const name of staticNames) {
    const score = scores[name === 'stableMuted' ? 'muted' : name]
    assert.deepEqual(
      score,
      {
        hits: targets.reduce((s, r) => s + r.hitFirst[name], 0),
        log: targets.reduce((s, r) => s + r.logFirst[name], 0) / targets.length,
      },
      name,
    )
  }
})
