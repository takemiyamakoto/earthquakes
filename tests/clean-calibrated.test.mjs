import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readFileSync } from 'node:fs'
import { hash } from '../scripts/clean-lock.mjs'
import { check } from '../scripts/score-interactions.mjs'
import { inputs } from '../scripts/score-clean.mjs'
import { interactionReplay } from '../src/interaction-replay.ts'
import { mask } from '../src/learning.ts'
const json = (name) => JSON.parse(readFileSync('public/data/' + name + '.json'))
const scores = json('calibrated-score')
test('the calibration passed its earlier gate and keeps the original matched outcome population', () => {
  check()
  assert.equal(hash('public/data/calibrated-lock.json'), scores.lock)
  const original = json('clean-score')
  for (const sample of [['scores'], ['allFirst'], ['unpinned'], ['years', '2024'], ['years', '2025']]) {
    const a = sample.reduce((v, k) => v[k], original),
      b = sample.reduce((v, k) => v[k], scores)
    assert.deepEqual(a.clean, b.original)
    assert.deepEqual(a.refitted, b.originalFixed)
    assert.equal(a.events, b.events)
  }
  for (const [key, c] of Object.entries(scores.comparisons)) {
    const rows = scores.switches[key]
    assert.equal(rows.length, c.gained + c.lost)
    assert.equal(scores.scores.clean.hits - scores.scores[key].hits, c.gained - c.lost)
    assert.deepEqual(rows.filter((e) => e.change === 'gained').length, c.gained)
  }
})
test('calibrated and fixed maps reproduce changed outcomes, including reverse replay', () => {
  const { cells, base, fit, catalog, model, small, prior, clean } = inputs()
  const engine = interactionReplay(
    cells,
    base,
    fit,
    catalog,
    model,
    small,
    prior,
    clean,
    json('calibrated-model'),
  )
  for (const e of scores.switches.off.toReversed()) {
    const t = Date.parse(e.issue),
      frame = engine.snapshot(t)
    const fixed = engine.snapshot(t, true)
    assert.equal(cells.index(e.lat, e.lon), e.cell)
    assert.equal(mask(frame.p)[e.cell], Number(e.rank <= 3667))
    assert.equal(mask(fixed.p)[e.cell], Number(e.otherRank <= 3667))
    assert.equal(frame.seen.has(e.cell), false)
    assert.deepEqual(frame.other, fixed.p)
    assert(Math.abs(Math.log(frame.p[e.cell] / fixed.p[e.cell]) - e.logRatio) < 1e-12)
    assert(fixed.peak === 0 && frame.peak > 0)
  }
})
