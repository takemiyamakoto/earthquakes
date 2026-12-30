import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { position } from '../scripts/clean-audit.mjs'
import { mask } from '../src/learning.ts'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const joint = JSON.parse(read('public/data/novel-paired.json'))
const audit = JSON.parse(read('public/data/clean-audit.json'))
const { groups, selected, flips, months } = audit
const close = (x, y) => assert(Math.abs(x - y) < 1e-9, [x, y].join(' vs '))

test('reinserting one cell excludes its old score and preserves the index tie rule', () => {
  const p = Float64Array.from({ length: 81 }, (_, i) => (i * 5) % 13)
  for (let i = 0; i < p.length; i++) {
    for (const x of [0, 1, 11, 12, 12.5, p[i]]) {
      const q = p.slice()
      q[i] = x
      const sort = Array.from(q.keys()).sort((a, b) => q[b] - q[a] || a - b)
      assert.equal(position(p, i, x), sort.indexOf(i) + 1)
      assert.equal(position(p, i, x) <= Math.ceil(0.05 * p.length), !!mask(q)[i])
    }
  }
})

test('the joint attribution reproduces the earlier replay and both depth partitions', () => {
  for (const [file, digest] of Object.entries(audit.hashes))
    assert.equal(createHash('sha256').update(read(file)).digest('hex'), digest)
  for (const k of ['first', 'all', 'withoutTen']) {
    const g = groups[k],
      ref = joint[k].scores
    assert.equal(g.events, ref.events)
    assert.equal(g.hits, ref.novel.hits)
    assert.equal(g.fixedHits, ref.still.hits)
    close(g.log, ref.novel.log)
    close(g.fixedLog, ref.still.log)
  }
  for (const [name, left, right] of [
    ['all', 'first', 'repeat'],
    ['all', 'ten', 'withoutTen'],
    ['ten', 'firstTen', 'repeatTen'],
    ['withoutTen', 'firstWithoutTen', 'repeatWithoutTen'],
    ['first', 'firstTen', 'firstWithoutTen'],
    ['repeat', 'repeatTen', 'repeatWithoutTen'],
  ]) {
    const g = groups[name],
      a = groups[left],
      b = groups[right]
    for (const k of ['events', 'gained', 'lost', 'hits', 'fixedHits', 'nearInside', 'nearOutside', 'total'])
      close(g[k], a[k] + b[k])
    for (const k of ['local', 'normalization', 'log', 'fixedLog', 'change'])
      close(g[k] * g.events, a[k] * a.events + b[k] * b.events)
  }
  assert.equal(groups.firstWithoutTen.events, 2348)
  for (const g of Object.values(groups)) {
    assert.equal(g.hits - g.fixedHits, g.gained - g.lost)
    close(g.change, g.log - g.fixedLog)
    close(g.change, g.local + g.normalization)
    if (g.eligible) {
      assert.equal(g.eligible.hits - g.eligible.fixedHits, g.eligible.gained - g.eligible.lost)
      close(g.change, g.eligible.conditional + g.eligible.mass)
    }
  }
})

test('first-event losses reconcile by month and by eligible probability mass', () => {
  assert.equal(months.length, 24)
  assert.equal(new Set(months.map((m) => m.month)).size, 24)
  assert.equal(months[0].month, '2024-01')
  assert.equal(months.at(-1).month, '2025-12')
  const sum = (k) => months.reduce((n, m) => n + m[k], 0)
  assert.equal(sum('first'), groups.first.events)
  close(sum('change'), groups.first.total)
  close(sum('withoutTen'), groups.firstWithoutTen.total)
  close(sum('mass'), groups.first.events * groups.first.eligible.mass)
  const ref = joint.eligible.scores
  close(groups.first.eligible.conditional, ref.novel.log - ref.still.log)
  assert.equal(groups.first.eligible.hits, ref.novel.hits)
  assert.equal(groups.first.eligible.fixedHits, ref.still.hits)
  const clean = groups.firstWithoutTen
  for (const [key, group] of [
    ['unchanged', clean],
    ['eligible', clean.eligible],
  ]) {
    const c = audit.firstWithoutTenRanges[key]
    assert.equal(c.gained, group.gained)
    assert.equal(c.lost, group.lost)
    assert(c.log[0] <= c.log[1] && c.hitRate[0] <= c.hitRate[1])
  }
})

test('the nine joint switches match the published ranks and raw score changes', () => {
  assert.equal(flips.length, joint.flips.length)
  for (const [i, f] of flips.entries()) {
    const ref = joint.flips[i]
    assert.equal(f.id, ref.id)
    assert.equal(f.first, ref.first)
    assert.equal(f.ten, ref.ten)
    assert.equal(f.rank, ref.rank)
    assert.equal(f.fixedRank, ref.otherRank)
    assert.equal(f.rank <= selected, f.local > f.cutoff)
    close(f.local + f.normalization, ref.logRatio)
    close(f.cutoff + f.normalization, ref.logCut)
  }
  const clean = flips.filter((f) => f.first && !f.ten)
  assert.equal(clean.filter((f) => f.rank <= selected).length, groups.firstWithoutTen.gained)
  assert.equal(clean.filter((f) => f.rank > selected).length, groups.firstWithoutTen.lost)
})

test('the fixed-depth sensitivity separates local switches from changes elsewhere', () => {
  const clean = flips.filter((f) => f.first && !f.ten)
  const ten = flips.filter((f) => f.first && f.ten)
  assert.equal(clean.length, 4)
  assert(clean.every((f) => f.localRank <= selected === f.rank <= selected))
  assert.equal(clean.filter((f) => f.peersRank <= selected && f.rank <= selected).length, 1)
  assert.equal(ten.length, 4)
  assert(ten.every((f) => f.rank <= selected))
  const fromPeers = ten.filter((f) => f.localRank > selected && f.peersRank <= selected)
  assert.deepEqual(
    fromPeers.map((f) => f.issue),
    ['2024-08-30', '2025-09-21'],
  )
  assert.equal(groups.firstWithoutTen.nearOutside, 7)
  assert.equal(months.filter((m) => m.mass < 0).length, 23)
  assert.equal(((100 * groups.firstTen.total) / groups.first.total).toFixed(1), '98.9')
})
