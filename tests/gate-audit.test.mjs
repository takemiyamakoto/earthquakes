import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readFileSync } from 'node:fs'
import { projectedChanges } from '../scripts/gate-audit.mjs'
import { hash } from '../scripts/clean-lock.mjs'

const load = (name) => JSON.parse(readFileSync('public/data/' + name + '.json'))
const close = (a, b) => assert(Math.abs(a - b) < 1e-10, [a, b].join(' vs '))
const sum = (a) => a.reduce((s, v) => s + v, 0)

test('the taper uses the old cutoff while the expectation uses recalibrated probabilities', () => {
  const ratio = Math.exp(-0.725)
  const q = [0, 1, ratio, 1 / ratio, 0.1, 10]
  const off = [0, 0.4, 0.2, 0.1, 0.2, 0.1]
  const projection = Float64Array.from(q.flatMap(() => [1, -2, 3]))
  const trust = [1, 0.5, 1, 0.2, 1, 1]
  const { effects, weight, expected } = projectedChanges(q, 1, off, projection, trust)
  for (const [i, w] of [0, 1, 0.5, 0.5, 0, 0].entries()) {
    close(weight[i], w)
    for (const [k, c] of [1, -2, 3].entries()) close(effects[3 * i + k], c * trust[i] * w)
  }
  for (const [k, c] of [1, -2, 3].entries()) close(expected[k], c * (0.4 * 0.5 + 0.2 * 0.5 + 0.1 * 0.1))
  assert.throws(() => projectedChanges(q, 1, off.with(0, 0.01), projection, trust))
})

test('all five comparisons reproduce the locked scores, map substitutions and paired intervals', () => {
  const a = load('gate-audit'),
    old = load('gate-score')
  for (const [file, digest] of Object.entries(a.hashes)) assert.equal(hash(file), digest)
  assert.equal(a.days, 731)
  assert.equal(a.selected, 3667)
  assert.equal(a.all.events, old.scores.events)
  assert.equal(a.all.hits, old.scores.gate.hits)
  assert.deepEqual(a.scores.gate, old.scores.gate)
  for (const key of ['off', 'historical', 'open', 'unweighted', 'patchOnly']) {
    assert.deepEqual(a.scores[key], old.scores[key])
    assert.deepEqual(a.comparisons[key], old.comparisons[key])
    assert.equal(a.comparisons[key].gained + a.comparisons[key].lost, 0)
    assert.equal(a.changes[key], old.changes[key])
  }
})

test('gated local projection, global normalization and movement components explain both calendar years', () => {
  const a = load('gate-audit'),
    old = load('gate-score')
  for (const [subset, scores] of [
    [a, a.scores],
    [a.years[2024], old.years[2024]],
    [a.years[2025], old.years[2025]],
  ]) {
    const { all, hits, misses } = subset
    for (const key of [
      'events',
      'hits',
      'up',
      'down',
      'localOnlyFlips',
      'peersOnlyFlips',
      'raised',
      'lowered',
      'unsupported',
      'outsideWindow',
      'partialWindow',
      'fullWindow',
    ])
      assert.equal(all[key], hits[key] + misses[key])
    close(all.total, hits.total + misses.total)
    close(all.log, scores.gate.log - scores.off.log)
    for (const k of ['historical', 'unweighted', 'patchOnly']) close(all[k], scores[k].log - scores.off.log)
    for (const g of [all, hits, misses]) {
      assert.equal(g.outsideWindow + g.partialWindow + g.fullWindow, g.events)
      assert(g.raised + g.lowered <= g.partialWindow + g.fullWindow)
      close(g.log * g.events, g.total)
      close(g.local + g.normalization, g.log)
      close(g.historical + g.weekly, g.log)
      close(g.historicalLocal + g.weeklyLocal, g.local)
      close(sum(g.observed), g.local)
      for (const [k, v] of g.excess.entries()) close(v, g.observed[k] - g.expected[k])
      close(sum(g.excess) - g.cost, g.log)
      assert(g.cost >= 0)
    }
  }
  assert.equal(a.months.length, 24)
  for (const [y, year] of Object.entries(a.years)) {
    const m = a.months.filter((m) => m.month.startsWith(y))
    assert.equal(m.length, 12)
    close(sum(m.map((x) => x.total)), year.all.total)
    assert.equal(sum(m.map((x) => x.events)), year.all.events)
  }
})

test('the named examples account for all near-cutoff ranks and isolated hit changes', () => {
  const a = load('gate-audit')
  const near = a.examples.filter((r) => r.offRank > a.selected - 100 && r.offRank <= a.selected + 100)
  assert.equal(near.length, a.inside.events + a.outside.events)
  assert.equal(new Set(a.examples.map((r) => r.id)).size, a.examples.length)
  for (const r of a.examples) {
    close(sum(r.parts), r.local)
    close(r.after - r.before, r.local - r.threshold)
    assert.equal(r.offRank <= a.selected, r.rank <= a.selected)
  }
  for (const [field, n] of [
    ['localRank', a.all.localOnlyFlips],
    ['peersRank', a.all.peersOnlyFlips],
  ])
    assert.equal(a.examples.filter((r) => r[field] <= a.selected !== r.offRank <= a.selected).length, n)
  close(Math.min(...a.examples.map((r) => Math.abs(r.after))), a.all.minAbsAfter)
  close(Math.min(...a.examples.filter((r) => r.rank > a.selected).map((r) => -r.after)), a.misses.minAbsAfter)
})

test('negative local updates canceled two possible gains and the year reversal survives dropping any month', () => {
  const a = load('gate-audit')
  assert.equal(a.outside.events, 4)
  assert.equal(a.outside.lowered, 4)
  assert.equal(a.outside.fullWindow, 4)
  assert.equal(a.all.localOnlyFlips, 0)
  assert.equal(a.all.peersOnlyFlips, 2)
  for (const id of ['us7000mcrx', 'us6000rmka']) {
    const r = a.examples.find((x) => x.id === id)
    assert(r.offRank > a.selected && r.peersRank <= a.selected && r.rank > a.selected)
    assert(r.local < r.threshold && r.after < r.before)
  }
  for (const [y, year] of Object.entries(a.years)) {
    const sign = y === '2024' ? 1 : -1
    for (const m of a.months.filter((r) => r.month.startsWith(y)))
      assert(sign * (year.all.total - m.total) > 0)
  }
})
