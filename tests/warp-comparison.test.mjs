import { test } from 'node:test'
import assert from 'node:assert/strict'
import { hash } from '../scripts/clean-lock.mjs'
import { root, json } from '../scripts/warp-lock.mjs'

const score = json(root + 'score.json')
const check = json(root + 'comparison.json')
const { scores } = score
test('the exploratory omission leads the locked table without replacing its selected rule', () => {
  assert.equal(check.score, hash(root + 'score.json'))
  assert.equal(check.candidate, 'withoutErrors')
  assert.equal(score.verdict.strict, false)
  assert.equal(check.verdict.strict, true)
  const others = []
  for (const group of [scores, ...Object.values(score.previous)]) {
    if (group.events !== undefined) assert.equal(group.events, scores.events)
    for (const [name, v] of Object.entries(group)) {
      if (name === 'events' || (group === scores && name === check.candidate)) continue
      others.push(v)
      assert(v.hits < scores[check.candidate].hits)
      assert(v.log < scores[check.candidate].log)
    }
  }
  for (const key of ['hits', 'log'])
    assert.equal(check.verdict[key][1][key], Math.max(...others.map((v) => v[key])))
  assert.equal(scores.warp.hits, scores.off.hits)
  assert.equal(scores.withoutErrors.hits, scores.off.hits + 1)
  for (const [k, pair] of Object.entries(check.comparisons)) {
    assert.equal(pair.gained - pair.lost, scores.withoutErrors.hits - scores[k].hits)
    assert.equal(pair.gained + pair.lost, check.switches[k].length)
    for (const r of check.switches[k]) {
      assert.equal(r.rank <= 3667, r.change === 'gained')
      assert.equal(r.otherRank <= 3667, r.change === 'lost')
    }
  }
  for (const metric of ['hitRate', 'log']) {
    const [lo, hi] = check.comparisons.off[metric]
    assert(lo < 0 && hi > 0)
  }
})
test('all five changes reconcile the archived ranks, local log gains and moving cutoff', () => {
  const threshold = json(root + 'threshold.json')
  assert.equal(threshold.score, check.score)
  const rows = check.switches.off
  assert.equal(rows.length, 5)
  assert.deepEqual(
    threshold.rows.map((e) => e.id),
    rows.map((e) => e.id),
  )
  for (const [i, r] of rows.entries()) {
    const t = threshold.rows[i],
      saved = score.boundary.find((e) => e.id === r.id)
    assert.deepEqual(
      [r.issue, r.cell, r.rank, r.otherRank],
      [saved.issue, saved.cell, saved.ranks.withoutErrors, saved.ranks.off],
    )
    assert.equal(r.logRatio, t.logGain)
    assert(Math.abs(t.after - t.before - t.logGain + t.cutChange) < 1e-12)
    assert.equal(t.after >= 0, r.change === 'gained')
    assert.equal(t.before >= 0, r.change === 'lost')
  }
  assert.equal(rows.filter((r) => r.change === 'gained' && r.logRatio < 0).length, 2)
})
test('the retrospective six-direction adjustment preserves all off hits and isolates weekly changes', () => {
  const w = json(root + 'weekly.json')
  for (const [file, digest] of Object.entries(w.hashes)) assert.equal(hash(file), digest)
  assert.deepEqual(w.comparisons.off, check.comparisons.off)
  for (const keys of [['scores'], ['years', '2024'], ['years', '2025'], ['unpinned'], ['allFirst']]) {
    const followup = keys.reduce((x, k) => x[k], w)
    const previous = keys.reduce((x, k) => x[k], score)
    assert.deepEqual(followup.off, previous.off)
    assert.deepEqual(followup.lean, previous.withoutErrors)
    assert.equal(followup.events, previous.events)
  }
  const six = w.scores.historical
  assert(six.hits > scores.withoutErrors.hits && six.log > scores.withoutErrors.log)
  assert.deepEqual([w.sixVsOff.gained, w.sixVsOff.lost], [2, 0])
  assert.equal(six.hits, scores.off.hits + w.sixVsOff.gained)
  assert.equal(w.comparisons.historical.gained - w.comparisons.historical.lost, w.scores.lean.hits - six.hits)
  const expected = new Map()
  for (const e of [...w.switches.off, ...w.switches.historical]) {
    const { historical, off } = e.ranks
    if (historical <= 3667 !== off <= 3667) expected.set(e.id, [historical, off])
  }
  assert.deepEqual(
    w.sixVsOff.switches.map((e) => [e.id, [e.rank, e.otherRank]]),
    [...expected],
  )
  assert.deepEqual(expected.get('ak024vrx24o'), [3667, 3703])
  assert.deepEqual(expected.get('us7000mcrx'), [3583, 3673])
  for (const interval of [w.sixVsOff.hitRate, w.sixVsOff.log]) assert(interval[0] <= 0 && interval[1] >= 0)
})
