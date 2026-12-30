import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { attribute, project } from '../scripts/combined-diagnosis.mjs'

const read = (name) => readFileSync(new URL('../public/data/' + name, import.meta.url))
const report = JSON.parse(read('combined-diagnosis.json'))
const close = (x, y, error = 1e-10) => assert(Math.abs(x - y) < error, x + ' vs ' + y)

test('the projected map preserves selected cells and reallocates only the conflicting mass', () => {
  const input = [0.25, 0.1, 0.6, 0.05]
  const rank = [2, 1, 3, 4]
  const { p, rank: out } = project(input, rank, 2)
  assert.deepEqual([...out], [1, 2, 3, 4])
  close(p[0], 0.95 / 3, 1e-6)
  close(p[1], p[0])
  close(p[3], 0.05, 1e-7)
  assert(p[1] > p[2])
  close(
    p.reduce((a, b) => a + b),
    1,
    1e-6,
  )
  assert.deepEqual([...project(p, out, 2).p], [...p])
  assert.throws(() => project([0, 1], [1, 2], 1))
})

test('mask and intensity receive half of the interaction in either exchange order', () => {
  const a = attribute(-5, 7, -8),
    b = attribute(-5, -8, 7)
  close(a.maskGain, 5)
  close(a.intensityGain, -10)
  close(a.maskGain, b.intensityGain)
  close(a.intensityGain, b.maskGain)
})

test('diagnostic samples and attribution reproduce the original locked scores', () => {
  const score = JSON.parse(read('frontier-score.json')).comparisons.initial
  const { samples, examples, geometry, intervals, sources } = report
  assert.equal(createHash('sha256').update(read('frontier-effects.bin')).digest('hex'), sources.effectsSha256)
  assert.deepEqual(intervals, score.bootstrap)
  for (const [key, r] of Object.entries(samples)) {
    close(r.gain, r.maskGain + r.intensityGain)
    assert.equal(r.frontierHits - r.combinedHits, r.gained - r.lost)
    const original = key === 'all' ? score : (score[key] ?? score.years[key])
    if (!original) continue
    assert.equal(r.events, original.events)
    assert.equal(r.frontierHits, original.hits)
    assert.equal(r.combinedHits, original.historyHits)
    close(r.gain, original.gain)
  }
  const { all, firstPerMonth: first, repeats, withoutLargestLoss: other } = samples
  assert.equal(all.events, first.events + repeats.events)
  for (const key of ['gain', 'maskGain', 'intensityGain', 'geometryGain']) {
    close(all.events * all[key], first.events * first[key] + repeats.events * repeats[key])
  }
  assert.equal(all.events - other.events, examples.largestLogLoss.events)
  close(all.gain * all.events, other.gain * other.events + examples.largestLogLoss.logTotal)
  assert.equal(geometry.months.hits, 0)
  assert.equal(geometry.repeats.hits, 0)
  assert.equal(geometry.ranking.hits, geometry.all.hits)
  assert.equal(geometry.all.hits, all.geometryHits)
  close(geometry.all.gain, all.geometryGain)
  assert(examples.largestGeometryGain.mutedRank > report.selected)
  assert(examples.largestGeometryGain.frontierRank <= report.selected)
  assert(examples.largestGeometryLoss.frontierRank > report.selected)
  assert(examples.largestGeometryLoss.mutedRank <= report.selected)
})
