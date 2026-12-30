import assert from 'node:assert/strict'
import { test } from 'node:test'
import { report } from '../scripts/novel-report.mjs'

function event(time, cell, first, ten, novel, other, diff) {
  return {
    time: Date.parse(time),
    cell,
    first,
    ten,
    hit: { novel, other },
    log: { novel: -5 + diff, other: -5 },
    ...(first
      ? { hitFirst: { novel: 1, other }, logFirst: { novel: -1, other: -2 } }
      : {}),
  }
}

const rows = [
  event('2024-12-01T01:00Z', 12, true, false, 1, 0, 2),
  event('2024-12-01T02:00Z', 12, false, true, 1, 0, 2),
  event('2024-12-22T03:00Z', 1, true, true, 0, 1, -1),
  event('2025-01-01T00:00Z', 12, true, false, 0, 1, -1),
]

test('paired calendar-month resampling preserves cluster size and uses event denominators', () => {
  const original = structuredClone(rows)
  const s = report(rows)
  assert.deepEqual(report(rows), s)
  assert.deepEqual(original, rows)
  assert.deepEqual(s.all.scores, {
    events: 4,
    novel: { hits: 2, log: -4.5 },
    other: { hits: 2, log: -5 },
  })
  assert.deepEqual(s.all.comparisons.other, {
    gained: 2,
    lost: 2,
    hitRate: [-1, 1 / 3],
    log: [-1, 1],
  })
  assert.deepEqual(s.years[2024].all.novel, { hits: 2, log: -4 })
  assert.deepEqual(s.years[2025].all.novel, { hits: 0, log: -6 })
})

test('raw and conditioned first events have identical rows and distinct map scores', () => {
  const { first, withoutTen, eligible, years } = report(rows)
  assert.equal(first.scores.events, 3)
  assert.equal(eligible.scores.events, first.scores.events)
  assert.deepEqual(first.scores.novel, { hits: 1, log: -5 })
  assert.deepEqual(first.comparisons.other.log, [-1, 0.5])
  assert.equal(first.comparisons.other.lost, 2)
  assert.deepEqual(eligible.scores.novel, { hits: 3, log: -1 })
  assert.deepEqual(eligible.comparisons.other, {
    gained: 1,
    lost: 0,
    hitRate: [0, 0.5],
    log: [1, 1],
  })
  assert.equal(withoutTen.scores.events, 2)
  assert.deepEqual(withoutTen.scores.novel, { hits: 1, log: -4.5 })
  assert.equal(years[2024].first.events, 2)
  assert.equal(years[2024].eligible.events, 2)
  assert.equal(years[2024].withoutTen.events, 1)
})

test('report rejects invalid observation order, duplicate firsts and unpaired scores', () => {
  assert.throws(() => report([]))
  assert.throws(() => report(rows.toReversed()))
  assert.throws(() => report([rows[0], rows[0]]))
  assert.throws(() => report([{ ...rows[0], logFirst: { novel: -1 } }]))
  assert.throws(() => report([{ ...rows[0], hit: { novel: 2, other: 1 } }]))
  assert.throws(() => report([{ ...rows[0], log: { novel: NaN, other: -1 } }]))
})
