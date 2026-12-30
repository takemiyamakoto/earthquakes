import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { reports, day } from '../src/feed.ts'
import { firstIssue } from '../src/learning.ts'
import { endOfArchive } from '../src/learning-data.ts'

const read = (name) => readFileSync(new URL('../' + name, import.meta.url))
const summary = JSON.parse(read('public/data/learning-score.json'))
const events = (name) =>
  reports(read(name).toString()).map(({ id, time, mag, lat, lon }) => ({
    id,
    time: Math.round(time * day),
    mag,
    lat,
    lon,
  }))

test('archived daily comparisons cover the same events, areas and sources', () => {
  for (const [name, digest] of Object.entries({ ...summary.inputsSha256, ...summary.codeSha256 }))
    assert.equal(createHash('sha256').update(read(name)).digest('hex'), digest, name)
  assert.equal(summary.replay.all.events, 6382)
  assert.equal(summary.extension.all.events, 3367)
  assert.equal(summary.replay.withoutTen.events, 3406)
  assert(summary.extension.withoutTen.events < summary.extension.all.events)
  assert.equal(summary.months.length, 36)
  for (const [sample, months] of [
    [summary.replay, summary.months.slice(0, 24)],
    [summary.extension, summary.months.slice(24)],
  ]) {
    for (const [key, c] of Object.entries(sample.comparisons)) {
      assert.equal(c.gained - c.lost, sample.all.learning.hits - sample.all[key].hits)
      for (const k of ['learning', key]) {
        assert.equal(
          months.reduce((s, m) => s + m.scores[k].hits, 0),
          sample.all[k].hits,
        )
        assert(
          Math.abs(
            months.reduce((s, m) => s + m.scores[k].log * m.scores.events, 0) / sample.all.events -
              sample.all[k].log,
          ) < 1e-10,
        )
      }
    }
  }
})

test('the browser worker reproduces daily weights and earlier masks after an update', async () => {
  const replies = []
  globalThis.self = { postMessage: (m) => replies.push(m) }
  try {
    await import('../src/learning.worker.ts')
    const ask = (data) => {
      self.onmessage({ data })
      const result = replies.pop()
      assert.notEqual(result?.type, 'error', result?.message)
      return result
    }
    const bytes = read('public/data/stable.bin')
    const block = (j) =>
      Float32Array.from({ length: 73336 }, (_, i) => bytes.readFloatLE((73336 * j + i) * 4))
    const catalog = events('data/catalog.csv')
    const tail = events('data/confirm-2026.csv')
    ask({
      type: 'start',
      catalog,
      seeds: { stable: block(0), muted: block(3) },
      fit: JSON.parse(read('public/data/direct-volume.json')),
    })
    const before = ask({ type: 'catchup', events: tail, end: endOfArchive, id: 1 })
    const map = (time) => ask({ type: 'map', id: 1, time, arm: 'learning' })
    const latest = map(endOfArchive)
    assert.equal(latest.events.length, 0)
    assert.equal(latest.trained, 9749)
    assert.equal(
      latest.selected.reduce((n, x) => n + x, 0),
      summary.selected,
    )
    for (const [key, v] of Object.entries(summary.latest.shares))
      assert(Math.abs(latest.shares[key] - v) < 1e-10, key)
    for (const m of summary.months) {
      const i = (Date.parse(m.issue) - firstIssue) / day
      assert(Math.abs(before.trend[i] - m.shape) < 1e-10)
    }
    const newEvent = { id: 'synthetic', time: endOfArchive + 10, lat: 12, lon: 174, mag: 7 }
    const after = ask({ type: 'catchup', events: [...tail, newEvent], end: endOfArchive + day, id: 2 })
    assert.deepEqual(after.trend.slice(0, -1), before.trend)
    const rerun = map(endOfArchive)
    assert.deepEqual(rerun.selected, latest.selected)
    assert.equal(rerun.events[0].hit, rerun.events[0].rank <= summary.selected)
    assert.equal(map(endOfArchive + day).trained, 9750)

    // The on-demand weekly model and its matched control must agree with
    // the independent replay, even after a later report is appended.
    const weekly = (arm, date) => ask({ type: 'map', id: 3, time: Date.parse(date), arm })
    const changed = weekly('flex', '2026-10-03')
    const control = weekly('local', '2026-10-03')
    const event = (s) => s.events.find((e) => e.id === 'us6000tzdp')
    assert.deepEqual(changed.geometry.rates, control.geometry.rates)
    assert.equal(event(changed).rank, 3628)
    assert.equal(event(control).rank, 3669)
    assert.equal(event(control).otherRank, 3628)
    assert.equal(event(changed).otherRank, 3669)
    assert.equal(changed.peak[0], 0)
    assert.equal(changed.peak.at(-1).toFixed(2), '3.45')
    const cutoff = weekly('flex', '2026-06-28').events.filter((e) => e.otherRank)
    assert.equal(cutoff.length, 2)
    assert.ok(cutoff.every(e => e.shapeLog === 0 && e.rank === 3666 && e.otherRank === 3668))
    assert.equal(event(changed).hit, true)
    assert.equal(event(control).hit, false)
    assert.ok(event(changed).shapeLog > 0)
    assert.ok(weekly('flex', '2024-01-01').geometry.theta.every((d) => d === 0))
    assert.deepEqual(map(endOfArchive).selected, latest.selected)
    assert.deepEqual(weekly('flex', '2026-10-03').selected, changed.selected)
  } finally {
    delete globalThis.self
  }
})
