import assert from 'node:assert/strict'
import { test } from 'node:test'
import { hash } from '../scripts/clean-lock.mjs'
import { verify, json, root } from '../scripts/support-lock.mjs'
import { engine, verdict } from '../scripts/score-support.mjs'
import { mask } from '../src/learning.ts'
import { day } from '../src/feed.ts'

const locked = json(root + 'model.json'),
  data = json(root + 'score.json')
test('the locked choice used earlier windows only and a strict recent-period gate', () => {
  verify()
  assert.equal(hash(root + 'lock.json'), data.lock)
  const { validation: v, shift } = locked
  const base = v.windows.at(-1).scores[locked.tilt === 20 ? 1 : 0].full
  assert.deepEqual(
    v.windows.map((w) => w.year),
    [2016, 2018, 2020, 2022],
  )
  for (const r of v.rules) assert.deepEqual([r.count, r.through], [19650, 2015])
  assert.deepEqual(shift.early.years, [2016, 2018, 2020])
  assert.equal(shift.use, shift.results.full.hits > base.hits && shift.results.full.log > base.log / base.n)
  if (shift.use) assert.deepEqual(shift.final.years, [2016, 2018, 2020, 2022])
  assert.equal(locked.count, shift.early.count + base.n + 19650)
})
test('all matched baselines use the same event sample and ties cannot pass', () => {
  const old = json('public/data/clean-score.json'),
    cal = json('public/data/calibrated-score.json')
  assert.deepEqual(data.earlier, old.scores)
  assert.deepEqual(data.calibrated, cal.scores)
  assert.deepEqual(data.archived, old.staticEligible)
  assert.equal(Object.keys(data.archived).length, 67)
  assert.deepEqual(data.verdict, verdict(data.scores, old.scores, cal.scores, old.staticEligible))
  for (const keys of [['scores'], ['allFirst'], ['unpinned'], ['years', '2024'], ['years', '2025']]) {
    const pick = (d) => keys.reduce((v, k) => v[k], d)
    assert.equal(pick(data).events, pick(old).events)
    assert.deepEqual(pick(data).originalFixed, pick(old).refitted)
    assert.deepEqual(pick(data).calibrated, pick(cal).clean)
    assert.deepEqual(pick(data).calibratedFixed, pick(cal).refitted)
  }
  const fake = { hits: 6, log: -2 }
  assert.equal(verdict({ support: fake }, { sameHits: { hits: 6, log: -3 } }, {}, {}).strict, false)
  assert.equal(verdict({ support: fake }, {}, {}, { sameLog: { hits: 5, log: -2 } }).strict, false)
  assert.equal(verdict({ support: fake }, {}, {}, { both: { hits: 5, log: -3 } }).strict, true)
  for (const [key, c] of Object.entries(data.comparisons)) {
    const rows = data.switches[key]
    assert.equal(c.gained - c.lost, data.scores.support.hits - data.scores[key].hits)
    assert.equal(c.gained, rows.filter((r) => r.change === 'gained').length)
    assert.equal(c.lost, rows.filter((r) => r.change === 'lost').length)
    for (const r of rows) {
      assert.equal(r.rank <= 3667, r.change === 'gained')
      assert.equal(r.otherRank <= 3667, r.change === 'lost')
    }
    assert(c.log[0] <= c.log[1] && c.hitRate[0] <= c.hitRate[1])
  }
})
test('browser replay reproduces Azerbaijan and switching dates restores the weekly geometry', () => {
  const replay = engine(),
    event = data.azerbaijan
  const t = Date.parse(event.issue),
    i = event.cell
  assert.equal(event.id, 'us6000m4sd')
  const f = replay.snapshot(t)
  assert.equal(f.since, Date.UTC(2024, 0, 15))
  const maps = { support: f.p, off: f.other, ...f.checks(), ...f.previous() }
  for (const [name, p] of Object.entries(maps)) {
    assert(Math.abs(Math.log(p[i]) - event.log[name]) < 1e-12)
    assert.equal(mask(p)[i], event.hit[name])
    let rank = 1
    for (let j = 0; j < p.length; j++) if (p[j] > p[i] || (p[j] === p[i] && j < i)) rank++
    assert.equal(rank, event.ranks[name])
    for (const c of f.seen) assert.equal(p[c], 0)
  }
  const next = replay.snapshot(t + 7 * day)
  assert.notDeepEqual(f.geometry.theta, next.geometry.theta)
  const off = replay.snapshot(t, true)
  assert.deepEqual(off.p, f.other)
  assert.deepEqual(off.other, f.p)
  assert.equal(off.peak, 0)
  assert(f.peak > 0)
  assert.deepEqual(replay.snapshot(t).geometry.theta, f.geometry.theta)
  assert.throws(() => replay.snapshot(t + 1), RangeError)
  assert.throws(() => replay.snapshot(Date.UTC(2026, 0)), RangeError)
})

test('the weekly gain was already the final selected cell with all geometry updates off', () => {
  const audit = json(root + 'switches.json')
  assert.equal(audit.source, hash(root + 'score.json'))
  const rolling = data.switches.staticUpdate
  assert.equal(rolling.length, 1)
  const e = audit.results.find((r) => r.id === rolling[0].id)
  assert.deepEqual([e.comparison.staticUpdate.rank, e.rank, e.comparison.off.rank], [3668, 3662, 3667])
  const c = e.comparison.staticUpdate
  assert(c.logProbabilityChange < 0 && c.local > 0 && c.threshold < 0)
  assert(c.changeCellOnly <= 3667 && c.changePeersOnly <= 3667)
  assert.equal(data.switches.off.length, 0)
})
