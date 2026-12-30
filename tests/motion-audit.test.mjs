import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { hash } from '../scripts/clean-lock.mjs'
import { split, attribution } from '../scripts/motion-audit.mjs'

const load = (name) => JSON.parse(readFileSync('public/data/' + name + '.json'))
const close = (x, y) => assert(Math.abs(x - y) < 1e-10, [x, y].join(' vs '))

test('normalizing the update separates its local value and its average cost under the old map', () => {
  const p = [4 / 6, 1 / 6, 1 / 6, 0],
    q = [0.5, 0.25, 0.25, 0]
  const all = split(p, q, [1, 0, 0, 0])
  close(all.common, -Math.log(1.5))
  close(all.expected, 0.5 * Math.log(2))
  close(all.cost, Math.log(1.5) - 0.5 * Math.log(2))
  close(all.reverse, (2 / 3) * Math.log(2) - Math.log(1.5))
  const row = (i) => ({
    hit: { support: +(i === 0), off: +(i === 0) },
    log: { support: Math.log(p[i]), off: Math.log(q[i]) },
    info: { all },
  })
  const underOld = attribution([0, 0, 1, 2].map(row), 'all')
  close(underOld.alignment, 0)
  close(underOld.log, -all.cost)
  const underNew = attribution([0, 0, 0, 0, 1, 2].map(row), 'all')
  close(underNew.log, all.reverse)
  close(underNew.local + underNew.normalization, underNew.log)
  assert.throws(() => split([0.5, 0.2, 0.2, 0.1], q, [1, 0, 0, 0]))
})

test('motion audit matches the locked hit sets, changed areas and paired log ranges', () => {
  const a = load('motion-audit'),
    s = load('support-score')
  for (const [file, digest] of Object.entries(a.hashes)) assert.equal(hash(file), digest)
  for (const k of ['support', 'off', 'unsigned', 'staticUpdate']) {
    assert.deepEqual(a.scores[k], s.scores[k])
    if (k === 'support') continue
    assert.deepEqual(a.comparisons[k], s.comparisons[k])
    assert.equal(a.changes[k], s.changes[k])
  }
  assert.equal(a.all.events, s.scores.events)
  assert.equal(a.all.hits, s.scores.support.hits)
  assert.equal(a.links.all.gained + a.links.all.lost, 0)
  assert.equal(a.hits.events + a.misses.events, a.all.events)
  for (const k of ['up', 'down', 'localUp', 'localDown', 'unsupported', 'localOnlyFlips', 'peersOnlyFlips'])
    assert.equal(a.all[k], a.hits[k] + a.misses[k])
  for (const k of ['overall', 'signed']) close(a.all[k].total, a.hits[k].total + a.misses[k].total)
})

test('the signed projection, alternative attribution paths and UTC periods reconcile', () => {
  const a = load('motion-audit')
  for (const g of [a.all, a.hits, a.misses, a.inside, a.outside]) {
    if (!g.events) continue
    assert(g.maxResidual < 1e-10)
    close(
      g.components.reduce((s, v) => s + v, 0),
      g.signed.local,
    )
  }
  for (const [k, [from, to]] of Object.entries(a.paths)) {
    const v = a.links[k]
    close(v.log, a.scores[to].log - a.scores[from].log)
    assert.equal(v.gained - v.lost, a.scores[to].hits - a.scores[from].hits)
    close(v.increase + v.decrease, v.total)
    close(v.log * a.all.events, v.total)
    close(v.local + v.normalization, v.log)
    close(v.local - v.expected - v.cost, v.log)
    close(a.years[2024][k].total + a.years[2025][k].total, v.total)
    assert(v.cost >= 0 && v.reverseCost >= 0)
  }
  for (const field of ['total', 'local', 'normalization']) {
    close(a.links.evidence[field] + a.links.signed[field], a.links.all[field])
    close(a.links.historical[field] + a.links.weekly[field], a.links.all[field])
  }
  assert.equal(a.months.length, 24)
  close(
    a.months.reduce((s, m) => s + m.events * m.log, 0),
    a.links.all.total,
  )
  close(
    a.months.reduce((s, m) => s + m.events * m.signed, 0),
    a.links.signed.total,
  )
})

test('the decisive cases explain both one-hit gains over partial updates', () => {
  const a = load('motion-audit'),
    s = load('support-score')
  for (const arm of ['staticUpdate', 'unsigned']) {
    const [flip] = s.switches[arm]
    const e = a.examples.find((r) => r.id === flip.id)
    assert.equal(e.rank.support, flip.rank)
    assert.equal(e.rank[arm], flip.otherRank)
    assert(e.rank.off <= a.selected && e.rank[arm] > a.selected)
  }
  for (const r of a.examples) {
    close(r.local, r.evidence + r.signed)
    close(r.after - r.before, r.local - r.threshold)
    assert.equal(r.rank.off <= a.selected, r.rank.support <= a.selected)
  }
  close(Math.min(...a.examples.map((r) => Math.abs(r.after))), a.all.minAbsAfter)
  close(Math.min(...a.examples.map((r) => Math.abs(r.before))), a.all.minAbsBefore)
})

test('no single month accounts for the log loss and the closest miss lost ground locally', () => {
  const a = load('motion-audit')
  assert.equal(a.months.filter((m) => m.log < 0).length, 17)
  for (const m of a.months) {
    const rest = (a.links.all.total - m.log * m.events) / (a.all.events - m.events)
    assert(rest < 0)
  }
  assert.equal(a.all.localOnlyFlips, 3)
  assert.equal(a.all.peersOnlyFlips, 1)
  assert.equal(a.outside.events, 1)
  const near = a.examples.find((r) => r.id === 'us7000n8tu')
  close(-near.before, a.misses.minAbsBefore)
  close(-near.after, a.misses.minAbsAfter)
  assert(near.local < near.threshold)
  assert(near.peersRank <= a.selected && near.rank.support > a.selected)
})
