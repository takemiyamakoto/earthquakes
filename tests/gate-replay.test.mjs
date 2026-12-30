import assert from 'node:assert/strict'
import { test } from 'node:test'
import { hash } from '../scripts/clean-lock.mjs'
import { verify, json, root } from '../scripts/gate-lock.mjs'
import { engine, verdict } from '../scripts/score-gate.mjs'
import { mask } from '../src/learning.ts'
import { day } from '../src/feed.ts'

const locked = json(root + 'model.json'),
  data = json(root + 'score.json')
test('gate parameters and candidate selection stop before the replay', () => {
  verify()
  assert.equal(hash(root + 'lock.json'), data.lock)
  const { validation, model } = locked
  assert.deepEqual([model.through, model.count], [2023, 9857])
  for (const [k, b] of Object.entries(validation.candidates)) {
    assert.deepEqual([b.through, b.count], [2021, 7375])
    for (const p of Object.values(validation.scores[k])) assert.equal(p.n, 2482)
  }
  const better = ({ full, ...controls }) => {
    const opponents = [...Object.values(controls), ...Object.values(validation.previous)]
    return (
      full.hits > Math.max(...opponents.map((s) => s.hits)) &&
      full.log > Math.max(...opponents.map((s) => s.log))
    )
  }
  const merit = (s) => s.full.log + (5 * s.full.hits) / s.full.n
  const order = Object.entries(validation.scores).sort(
    ([, a], [, b]) => Number(better(b)) - Number(better(a)) || merit(b) - merit(a),
  )
  assert.equal(validation.pick, order[0][0])
  assert.equal(validation.strict, better(order[0][1]))
  assert.equal(model.tilt, validation.candidates[validation.pick].tilt)
  assert(model.gate.slice(6).some((x) => x > 0))
})
test('the gate must beat the strongest of every matched family on both metrics, with no ties', () => {
  const old = json('public/data/support-score.json')
  for (const k of ['earlier', 'calibrated', 'archived']) assert.deepEqual(data[k], old[k])
  assert.deepEqual(data.local, old.scores)
  assert.deepEqual(data.verdict, verdict(data.scores, old.earlier, old.calibrated, old.archived, old.scores))
  const best = { hits: 12, log: -2 },
    tie = { hits: 12, log: -3 },
    worse = { hits: 10, log: -2.2 }
  for (let j = 0; j < 4; j++) {
    const groups = Array.from({ length: 4 }, () => ({ a: worse }))
    assert.equal(verdict({ gate: best }, ...groups).strict, true)
    groups[j].a = tie
    assert.equal(verdict({ gate: best }, ...groups).strict, false)
    groups[j].a = { hits: 10, log: -2 }
    assert.equal(verdict({ gate: best }, ...groups).strict, false)
  }
  assert.equal(data.scores.events, 2348)
  assert.equal(data.unpinned.events, 2198)
  assert.equal(data.allFirst.events, 4175)
  for (const keys of [['scores'], ['years', '2024'], ['years', '2025'], ['unpinned'], ['allFirst']]) {
    const pick = (v) => keys.reduce((d, k) => d[k], v)
    const a = pick(data),
      b = pick(old)
    assert.equal(a.events, b.events)
    assert.deepEqual(a.support, b.support)
    assert.deepEqual(a.supportOff, b.off)
    assert.deepEqual(a.originalFixed, b.originalFixed)
  }
  for (const [k, c] of Object.entries(data.comparisons)) {
    const changes = data.switches[k]
    assert.equal(c.gained - c.lost, data.scores.gate.hits - data.scores[k].hits)
    assert.equal(c.gained + c.lost, changes.length)
    for (const e of changes) {
      assert.equal(e.rank <= 3667, e.change === 'gained')
      assert.equal(e.otherRank <= 3667, e.change === 'lost')
    }
  }
})
test('browser replay reproduces target ranks and log scores, including controls and nonsequential issues', () => {
  const replay = engine()
  for (const e of [data.kokopo, data.alotau, data.azerbaijan]) {
    const t = Date.parse(e.issue),
      i = e.cell
    const f = replay.snapshot(t)
    for (const [key, p] of Object.entries({ gate: f.p, off: f.other, ...f.ablations(), ...f.previous() })) {
      let rank = 1
      for (let j = 0; j < p.length; j++) if (p[j] > p[i] || (p[j] === p[i] && j < i)) rank++
      assert.equal(rank, e.ranks[key])
      assert.equal(mask(p)[i], e.hit[key])
      assert(Math.abs(Math.log(p[i]) - e.log[key]) < 1e-12)
      for (const j of f.seen) assert.equal(p[j], 0)
    }
    assert(f.peak > 0)
    assert.notDeepEqual(f.geometry.theta, replay.snapshot(t + 7 * day).geometry.theta)
    const fixed = replay.snapshot(t, true)
    assert.deepEqual(fixed.p, f.other)
    assert.deepEqual(fixed.other, f.p)
    assert.equal(fixed.peak, 0)
    assert.deepEqual(replay.snapshot(t).geometry.theta, f.geometry.theta)
  }
  assert.throws(() => replay.snapshot(Date.UTC(2024, 0) + 1), RangeError)
  assert.throws(() => replay.snapshot(Date.UTC(2026, 0)), RangeError)
})
