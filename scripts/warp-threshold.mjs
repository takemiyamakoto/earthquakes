// For archived flips, separate a change in probability at the epicenter
// from a change in the probability needed to cover exactly 5% of Earth.
import assert from 'node:assert/strict'
import { engine } from './score-warp.mjs'
import { hash } from './clean-lock.mjs'
import { root, json, store, verify } from './warp-lock.mjs'
import { cutoff } from '../src/warp-maps.ts'

verify()
const score = json(root + 'score.json')
assert.equal(score.lock, hash(root + 'lock.json'))
const replay = engine()
const changes = score.boundary.filter((e) => e.hit.withoutErrors !== e.hit.off)
const rows = changes.map(({ id, issue, cell, ranks, log, hit }) => {
  const f = replay.snapshot(Date.parse(issue + 'T00:00:00Z'))
  const { withoutErrors } = f.checksForScore()
  function margin(p, name) {
    const c = cutoff(p)
    assert.equal(log[name], Math.log(p[cell]))
    const rank = p.reduce((s, x, j) => s + Number(x > p[cell] || (x === p[cell] && j < cell)), 1)
    assert.equal(rank, ranks[name])
    assert.equal(rank <= 3667, !!hit[name])
    return Math.log(p[cell]) - Math.log(c)
  }
  const before = margin(f.other, 'off'),
    after = margin(withoutErrors, 'withoutErrors')
  const logGain = log.withoutErrors - log.off
  return { id, issue, cell, before, after, logGain, cutChange: logGain - (after - before) }
})
store(
  'threshold.json',
  JSON.stringify({ score: hash(root + 'score.json'), rows }, null, 2) + '\n',
  process.argv.includes('--check'),
)
console.table(rows)
