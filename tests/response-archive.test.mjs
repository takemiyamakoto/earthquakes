import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { checkResponse } from '../scripts/response-lock.mjs'
import { day, reports } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'

const read = (name) => readFileSync(new URL('../' + name, import.meta.url))
const json = (name) => JSON.parse(read('public/data/' + name + '.json'))
const digest = (path) => createHash('sha256').update(read(path)).digest('hex')

test('every earlier issue belongs to the locked training record and the early controls agree', () => {
  checkResponse()
  const model = json('response-model')
  const ref = json('response-reference')
  assert.equal(model.targets.reduce((a, b) => a + b), 65251)
  assert.equal(model.targets.slice(0, 6).reduce((a, b) => a + b), 40586)
  assert.equal(ref.pooled.events, 24665)
  assert.deepEqual(ref.pairs.map((p) => p.events), model.targets.slice(6))
  for (const [path, sha] of Object.entries(ref.inputsSha256)) assert.equal(sha, model.trainingFiles[path])
  for (const [path, sha] of Object.entries(ref.codeSha256)) assert.equal(digest(path), sha)
})

test('the six original changes decompose into location and cutoff and match the map audit', () => {
  const before = json('fixed-losses')
  const { rows, selected } = json('response-audit')
  assert.equal(before.selected, selected)
  assert.deepEqual(rows.map((r) => r.id), before.flips.map((r) => r.event.id))
  assert.equal(rows.length, 6)
  for (const [i, event] of rows.entries()) {
    const flip = before.flips[i]
    const gained = event.change === 'gained'
    assert.equal(event.ranks.constant > selected, gained)
    assert.equal(event.ranks.flex <= selected, gained)
    assert.equal(event.ranks.local <= selected, gained)
    assert(event.ranks.response > selected)
    for (const [k, s] of Object.entries(flip.scores)) assert.equal(event.ranks[k], s.rank)
    const margin = Math.log1p(event.localPct / 100) - Math.log1p(event.cutoffPct / 100)
    const parts = Object.values(flip.parts).map((p) => p.margin)
    assert(Math.abs(parts.reduce((a, b) => a + b) - margin) < 1e-10)
    if (!gained) assert.equal(Math.min(...parts), flip.parts.thirtyDay.margin)
  }
})

test('all gains and losses reconcile with the archived totals and the exact-depth sensitivity', () => {
  const changes = json('response-gains')
  const { replay, selected } = json('response-score')
  assert.equal(changes.scoresSha256, digest('public/data/response-score.json'))
  for (const k of ['plain', 'isotropic', 'frozen', 'constant']) {
    const rows = changes[k]
    assert.equal(new Set(rows.map((r) => r.id)).size, rows.length)
    for (const direction of ['gained', 'lost'])
      assert.equal(rows.filter((r) => r.change === direction).length, replay.comparisons[k][direction])
    const net = rows.filter((r) => !r.ten).reduce((a, r) => a + (r.change === 'gained' ? 1 : -1), 0)
    assert.equal(net, replay.withoutTen.response.hits - replay.withoutTen[k].hits)
    for (const r of rows) {
      assert.equal(r.rank <= selected, r.change === 'gained')
      assert.equal(r.otherRank > selected, r.change === 'gained')
      assert.equal(r.frozenRank <= selected, r.rank <= selected)
    }
  }
  assert.equal(new Set(changes.plain.map((r) => r.issue + '/' + r.cell)).size, 1)
  assert(changes.plain.every((r) => r.ten && r.relativePercent === 0 && r.shapePercent === 0))
})

test('the globe worker reproduces archive ranks and log changes with each response control', async (t) => {
  const cells = new Cells(240)
  const block = (name, j) => {
    const b = read('public/data/' + name + '.bin')
    return Float32Array.from({ length: cells.n }, (_, i) => b.readFloatLE(4 * (j * cells.n + i)))
  }
  let result
  const original = Object.getOwnPropertyDescriptor(globalThis, 'self')
  t.after(() => {
    if (original) Object.defineProperty(globalThis, 'self', original)
    else delete globalThis.self
  })
  globalThis.self = { postMessage(value) { result = value } }
  await import('../src/learning.worker.ts')
  function send(data) {
    result = undefined
    self.onmessage({ data })
    assert.notEqual(result?.type, 'error', result?.message)
    return result
  }
  const catalog = reports(read('data/catalog.csv').toString()).map(({ time, id, mag, lat, lon }) =>
    ({ time: Math.round(time * day), id, mag, lat, lon }),
  )
  send({ type: 'start', fit: json('direct-volume'), catalog,
    seeds: { stable: block('stable', 0), muted: block('stable', 3) } })
  const end = Date.UTC(2026, 0)
  assert.equal(send({ type: 'catchup', id: 1, events: [], end }).end, end)
  send({ type: 'response', fit: json('discovery-volume'), model: json('response-model'),
    base: Float64Array.from(block('frontier', 3)) })
  const { examples } = json('response-score').replay
  for (const control of ['plain', 'isotropic', 'frozen']) {
    const row = examples[control].gained ?? examples[control].logGain
    const request = { type: 'map', id: 2, time: Date.parse(row.issue), arm: 'response', control }
    const map = send(request)
    const other = send({ ...request, arm: control })
    assert.equal(map.control, control)
    assert.equal(map.response.active, map.activity[(map.time - Date.UTC(2024, 0)) / day])
    assert.equal(map.selected.reduce((a, b) => a + b), 3667)
    const a = map.events.find((e) => e.id === row.id)
    const b = other.events.find((e) => e.id === row.id)
    assert.deepEqual([a.rank, b.rank], [row.rank, row.otherRank])
    assert.equal(a.otherRank, a.hit === b.hit ? undefined : b.rank)
    assert.equal(a.shapeLog, b.shapeLog)
    assert(Math.abs(a.shapeLog - row.logRatio) < 1e-10)
    assert(other.geometry.theta.every((x) => x === 0))
    assert(map.geometry.theta.some((x) => x !== 0))
    const local = send({ ...request, cell: row.cell })
    assert.deepEqual(local.events, map.events)
    assert.deepEqual(local.selected, map.selected)
    assert.equal(local.response.cell, row.cell)
    if (control === 'plain') {
      assert.equal(local.response.share, 0)
      assert.equal(local.response.source, null)
      assert(local.geometry.theta.every((x) => x === 0))
    }
    if (control === 'frozen') {
      assert(local.response.share > 0 && local.response.share <= 1)
      assert(local.response.source.time < request.time)
      assert(local.geometry.theta.some((x) => x !== 0))
    }
  }
})
