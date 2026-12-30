import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { margins, normalization } from '../scripts/rolling-audit.mjs'
import { hash } from '../scripts/clean-lock.mjs'

const load = (name) => JSON.parse(readFileSync('public/data/' + name + '.json'))
const close = (x, y) => assert(Math.abs(x - y) < 1e-10, [x, y].join(' vs '))

test('a local gain can beat the old cutoff and still miss the moving cutoff', () => {
  const q = [5, 4, 1, 0].map((x) => x / 10)
  const p = [8, 7, 1, 0].map((x) => x / 16)
  const ratio = normalization(p, q, [1, 1, 0, 0])
  close(ratio, 10 / 16)
  const m = margins(p, q, 1, ratio, p[0], q[0])
  close(m.local, Math.log(7 / 4))
  close(m.threshold, Math.log(8 / 5))
  close(m.after - m.before, m.local - m.threshold)
  assert.deepEqual([m.staticRank, m.localRank, m.peersRank, m.rollingRank], [2, 1, 2, 2])
  assert.throws(() => normalization(p, q, [0, 1, 0, 0]))
  assert.throws(() => normalization(p, q, [1, 1, 1, 0]))
})

test('the rolling replay reproduces both archived arms and paired month ranges', () => {
  const a = load('rolling-audit'),
    old = load('clean-score')
  for (const [path, digest] of Object.entries(a.hashes)) assert.equal(hash(path), digest)
  for (const sample of ['scores', 'allFirst']) {
    assert.equal(a[sample].events, old[sample].events)
    for (const arm of ['clean', 'staticUpdate']) assert.deepEqual(a[sample][arm], old[sample][arm])
  }
  assert.deepEqual(a.vsStatic, old.comparisons.staticUpdate)
  assert.equal(a.vsHeld.gained - a.vsHeld.lost, a.scores.clean.hits - a.scores.held.hits)
  assert.equal(a.targets.hits, a.scores.clean.hits)
  close(a.targets.meanLogGain, a.scores.clean.log - a.scores.staticUpdate.log)
  assert.equal(a.periods, Math.ceil(a.issues / a.stride))
  assert(a.changedDays > 0 && a.changedDays <= a.issues)
  assert(a.replaced >= a.changedDays && a.replaced <= a.changedDays * a.maxDaily)
})

test('margin and timing summaries account for exactly the same filtered first events', () => {
  const a = load('rolling-audit')
  for (const [left, right] of [
    [a.hits, a.misses],
    [a.firstWeek, a.secondWeek],
  ]) {
    for (const k of [
      'events',
      'hits',
      'priorSince',
      'localUp',
      'localDown',
      'marginUp',
      'unsupported',
      'rankUp',
      'rankDown',
      'localOnlyFlips',
      'peersOnlyFlips',
    ])
      assert.equal(a.targets[k], left[k] + right[k])
    for (const k of ['meanLogGain', 'meanLocal', 'meanThreshold'])
      close(a.targets[k] * a.targets.events, left[k] * left.events + right[k] * right.events)
  }
  assert.equal(a.targets.events, 2348)
  assert.equal(a.vsStatic.gained + a.vsStatic.lost, 0)
  for (const r of [...a.closestInside, ...a.closestOutside, a.closestAfter, a.biggestLift]) {
    assert(!r.ten)
    assert(r.lag >= 0 && r.lag < a.stride)
    assert.equal(r.staticRank <= a.selected, !!r.hit.staticUpdate)
    assert.equal(r.rollingRank <= a.selected, !!r.hit.clean)
    close(r.after - r.before, r.local - r.threshold)
  }
  close(-a.closestAfter.after, a.misses.minAbsAfter)
})

test('all three near misses lost local intensity and none had newer same-cell reports', () => {
  const a = load('rolling-audit')
  assert.equal(a.replaced, 16088)
  assert.equal(a.changedDays, 731)
  assert.equal(a.targets.localOnlyFlips + a.targets.peersOnlyFlips, 0)
  assert.equal(a.misses.priorSince, 0)
  assert.equal(a.misses.unsupported + a.misses.localUp + a.misses.localDown, a.misses.events)
  assert.equal(a.nearOutside.events, 3)
  assert.equal(a.nearOutside.events, a.nearOutside.localDown)
  assert.equal(a.nearOutside.events, a.closestOutside.length)
  for (const r of a.closestOutside) {
    assert(r.staticRank > a.selected && r.staticRank <= a.selected + 100)
    assert(r.local < 0 && r.priorSince === 0 && !r.hit.clean)
  }
  const az = a.closestOutside.find((r) => r.id === 'us6000m4sd')
  const archive = load('clean-switches').refitted.find((r) => r.id === az.id)
  assert.equal(az.staticRank, archive.ranks.staticUpdate)
  assert.equal(az.rollingRank, archive.rank)
  close(az.local, archive.rolling)
})
