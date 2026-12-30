import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { hash } from '../scripts/clean-lock.mjs'

const json = (file) => JSON.parse(readFileSync('public/data/clean-' + file + '.json'))
const switches = json('switches'),
  score = json('score')
const inside = (rank) => rank <= score.selected

test('first-event switch diagnostics reconcile with every published movement control', () => {
  for (const [path, digest] of Object.entries(switches.hashes)) assert.equal(hash(path), digest)
  for (const k of ['refitted', 'off', 'staticUpdate']) {
    for (const side of ['gained', 'lost'])
      assert.equal(switches[k].filter((f) => f.change === side).length, score.comparisons[k][side])
    for (const f of switches[k]) {
      assert.equal(f.ranks[k], f.otherRank)
      assert.equal(inside(f.rank), f.change === 'gained')
      assert.equal(inside(f.otherRank), f.change === 'lost')
      assert.equal(inside(f.rank), f.logRatio > f.logCut)
      const terms = f.rolling + (k === 'staticUpdate' ? 0 : f.historical) + (k === 'refitted' ? f.level : 0)
      assert(Math.abs(f.local - terms) < 1e-10)
      assert(Math.abs(f.logRatio - f.local - f.normalization) < 1e-10)
    }
  }
  for (const [i, entry] of score.flips.entries())
    for (const [key, value] of Object.entries(entry)) assert.equal(switches.off[i][key], value)
})

test('the refitted-control loss is local and persists after disabling the shape change', () => {
  const [miss] = switches.refitted,
    [gain] = switches.off
  assert(!inside(miss.localRank) && inside(miss.peersRank))
  assert(!inside(miss.ranks.off) && !inside(miss.ranks.staticUpdate))
  assert(inside(gain.localRank) && inside(gain.peersRank))
  assert(inside(gain.ranks.refitted) && inside(gain.ranks.staticUpdate))
})
