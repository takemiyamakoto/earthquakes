import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { recorder, study, verifyControls } from '../scripts/score-deform.mjs'

const read = (name) => readFileSync(new URL('../' + name, import.meta.url))
const archived = JSON.parse(read('public/data/learning-score.json'))
const grid = { n: 3, index: (_lat, lon) => lon }
const forecast = (p) => ({ map: () => Float64Array.from(p), probability: (i) => p[i] })
function frame(date, cells) {
  const time = Date.parse(date)
  const flex = forecast([0.45, 0.45, 0.1])
  return {
    time,
    cells,
    events: cells.map((lon, i) => ({ id: date + '/' + i, lat: 0, lon, time: time + i })),
    issue: { flex, local: forecast([0.25, 0.65, 0.1]), learning: flex, constant: flex },
  }
}

test('daily ties, repeated cells, depth sensitivity and paired months use the same issued maps', () => {
  const { score, rows } = recorder(grid, new Set(['2024-01-01/1']))
  score(frame('2024-01-01', [0, 0, 1]))
  score(frame('2024-01-02', [0]))
  score(frame('2024-02-01', [1, 2]))
  const result = study(rows)
  assert.deepEqual(study(rows), result)
  assert.equal(result.all.events, 6)
  assert.equal(result.all.flex.hits, 3)
  assert.equal(result.all.local.hits, 2)
  assert(Math.abs(result.all.flex.log - (5 * Math.log(0.45) + Math.log(0.1)) / 6) < 1e-12)
  assert.equal(result.first.events, 4)
  assert.equal(result.first.flex.hits, 1)
  assert.equal(result.withoutTen.events, 5)
  assert.equal(result.withoutTen.flex.hits, 2)
  assert.equal(result.comparisons.local.gained, 3)
  assert.equal(result.comparisons.local.lost, 2)
  assert.deepEqual(result.comparisons.local.hitRate, [-0.5, 0.5])
  assert.deepEqual(result.comparisons.learning.log, [0, 0])
  assert.equal(result.examples.local.gained.hits, 2)
  assert.equal(result.examples.local.lost.hits, -1)
  assert.equal(result.examples.local.logGain.events, 2)
  assert.equal(result.examples.learning.gained, null)
})

test('a malformed daily distribution or mismatched issue cannot be scored', () => {
  const { score, rows } = recorder(grid, new Set())
  const f = frame('2024-01-01', [0])
  f.issue.flex = forecast([0.5, 0.5, 0])
  assert.throws(() => score(f), /probability/)
  f.issue.flex = forecast([0.5, 0.4, 0.2])
  assert.throws(() => score(f), /sum/)
  f.issue.flex = { ...forecast([0.5, 0.4, 0.1]), probability: () => 0.3 }
  assert.throws(() => score(f), /disagrees/)
  assert.equal(rows.length, 0)
})

test('control verification catches even a change to a single monthly or sensitivity score', () => {
  const copy = structuredClone(archived)
  verifyControls(copy, archived)
  copy.months[0].scores.learning.hits++
  assert.throws(() => verifyControls(copy, archived), /learning hits/)
  copy.months[0].scores.learning.hits--
  copy.extension.withoutTen.constant.log += 0.01
  assert.throws(() => verifyControls(copy, archived), /constant log/)
})

test('saved deformation replay matches all archived controls and gives paired changes on identical events', () => {
  const out = JSON.parse(read('public/data/deform-score.json'))
  verifyControls(out, archived)
  assert(out.codeSha256['src/deform.ts'])
  assert(out.codeSha256['scripts/score-deform.mjs'])
  assert(out.inputsSha256['public/data/learning-score.json'])
  for (const [name, digest] of Object.entries({ ...out.inputsSha256, ...out.codeSha256 }))
    assert.equal(createHash('sha256').update(read(name)).digest('hex'), digest, name)
  for (const [sample, months] of [
    [out.replay, out.months.slice(0, 24)],
    [out.extension, out.months.slice(24)],
  ]) {
    const { all, comparisons } = sample
    assert.equal(
      months.reduce((s, m) => s + m.scores.events, 0),
      all.events,
    )
    for (const key of ['local', 'learning', 'constant']) {
      const c = comparisons[key]
      assert.equal(c.gained - c.lost, all.flex.hits - all[key].hits)
      assert(c.gained + c.lost <= all.events)
      assert(c.hitRate[0] <= c.hitRate[1] && c.log[0] <= c.log[1])
    }
    for (const k of ['flex', 'local']) {
      assert.equal(
        months.reduce((s, m) => s + m.scores[k].hits, 0),
        all[k].hits,
      )
      const log = months.reduce((s, m) => s + m.scores[k].log * m.scores.events, 0)
      assert(Math.abs(log / all.events - all[k].log) < 1e-10)
    }
  }
})
