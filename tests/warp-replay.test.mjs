import assert from 'node:assert/strict'
import { test } from 'node:test'
import { hash } from '../scripts/clean-lock.mjs'
import { verify, json, root } from '../scripts/warp-lock.mjs'
import { engine, verdict } from '../scripts/score-warp.mjs'
import { day } from '../src/feed.ts'
import { mask } from '../src/learning.ts'

const data = json(root + 'score.json')
test('movement off is the identical earlier anchor and all comparisons require a strict win', () => {
  verify()
  assert.equal(data.lock, hash(root + 'lock.json'))
  const earlier = json('public/data/gate-score.json')
  for (const k of ['earlier', 'local', 'calibrated', 'archived'])
    assert.deepEqual(data.previous[k], earlier[k])
  assert.deepEqual(data.previous.gated, earlier.scores)
  assert.deepEqual(data.verdict, verdict(data.scores, data.previous))
  for (const keys of [['scores'], ['years', '2024'], ['years', '2025'], ['unpinned'], ['allFirst']]) {
    const pick = (s) => keys.reduce((a, k) => a[k], s)
    const a = pick(data),
      b = pick(earlier)
    for (const k of ['events', 'off', 'gate', 'originalFixed']) assert.deepEqual(a[k], b[k])
  }
  assert.equal(data.scores.events, 2348)
  const s = { warp: { hits: 2, log: -1 }, off: { hits: 1, log: -2 } }
  assert(verdict(s, {}).strict)
  assert(!verdict({ ...s, historical: { hits: 2, log: -2 } }, {}).strict)
  for (const group of Object.keys(data.previous)) {
    assert(!verdict(s, { [group]: { a: { hits: 2, log: -1.1 } } }).strict)
    assert(!verdict(s, { [group]: { a: { hits: 1, log: -1 } } }).strict)
  }
  for (const [k, pair] of Object.entries(data.comparisons)) {
    assert.equal(pair.gained - pair.lost, data.scores.warp.hits - data.scores[k].hits)
    assert.equal(pair.gained + pair.lost, data.switches[k].length)
    assert(pair.hitRate[1] >= pair.hitRate[0] && pair.log[1] >= pair.log[0])
    for (const e of data.switches[k]) {
      assert.equal(e.rank <= 3667, e.change === 'gained')
      assert.equal(e.otherRank <= 3667, e.change === 'lost')
    }
  }
})
test('the four audited misses and the old log loss reproduce both predecessor ranks', () => {
  const audit = json('public/data/gate-audit.json')
  for (const e of data.examples) {
    const a = audit.examples.find((t) => t.id === e.id)
    assert.deepEqual([e.issue, e.cell, e.ranks.gate, e.ranks.off], [a.issue, a.cell, a.rank, a.offRank])
  }
  for (const row of [...data.boundary, ...data.nearest, ...data.examples]) {
    const t = row.trace
    assert(Math.abs(t.after - t.before - t.logGain + t.cutChange) < 1e-12)
    for (const k of ['off', 'warp', 'gate']) {
      assert.equal(row.hit[k], Number(row.ranks[k] <= 3667))
    }
  }
  assert(data.nearest.every((e) => e.ranks.warp > 3667))
})
test('weekly shape and both moving and fixed maps reproduce archived cell probabilities on the globe', () => {
  const replay = engine()
  for (const e of [data.examples[3], data.examples[1]]) {
    const t = Date.parse(e.issue),
      i = e.cell,
      f = replay.snapshot(t)
    assert(f.peak > 0 && f.since <= t && t - f.since < 7 * day)
    const { gate, originalFixed, geometry, peak } = f.previous()
    assert.notDeepEqual(geometry.theta, f.geometry.theta)
    assert(peak > 0)
    for (const [name, p] of Object.entries({
      warp: f.p,
      off: f.other,
      gate,
      originalFixed,
      ...f.checksForScore(),
    })) {
      assert.equal(mask(p)[i], e.hit[name])
      assert(Math.abs(Math.log(p[i]) - e.log[name]) < 1e-12)
      for (const c of f.seen) assert.equal(p[c], 0)
    }
    const fixed = replay.snapshot(t, true)
    assert.deepEqual(fixed.p, f.other)
    assert.deepEqual(fixed.other, f.p)
    assert.equal(fixed.peak, 0)
    assert.notDeepEqual(replay.snapshot(t + 7 * day).geometry.theta, f.geometry.theta)
    assert.deepEqual(replay.snapshot(t).geometry.theta, f.geometry.theta)
  }
  assert.throws(() => replay.snapshot(Date.UTC(2024, 0) + 1), RangeError)
  assert.throws(() => replay.snapshot(Date.UTC(2026, 0)), RangeError)
})
