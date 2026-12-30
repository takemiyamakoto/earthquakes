// Cross-check the later study separately. Its forecasts were unavailable
// when Frontier's reference list was locked. Only the static task is shared.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const bytes = (path) => readFileSync(new URL('../' + path, import.meta.url))
const json = (path) => JSON.parse(bytes(path))
const dir = 'research/directional/results/'

test('the supplementary comparison uses the same events, area and score as Frontier', () => {
  const earlier = json('public/data/frontier-score.json')
  const expected = earlier.comparisons.incremental
  const model = json(dir + 'model.json')
  const lock = json(dir + 'freeze.json')
  const report = json(dir + 'score.json').static
  const { events, models } = report.pooled
  assert.equal(lock.catalogSha256, earlier.catalogSha256)
  for (const [path, digest] of [
    ['maps.bin', lock.mapsSha256],
    ['model.json', lock.modelSha256],
  ]) {
    assert.equal(
      createHash('sha256')
        .update(bytes(dir + path))
        .digest('hex'),
      digest,
    )
  }
  assert.deepEqual(
    [model.issue, model.trainingThrough, model.targetsAtIssue, model.cells, events],
    [2024, 2023, 0, expected.cells, expected.events],
  )
  const j = report.areas.indexOf(expected.area)
  assert.ok(j >= 0)
  for (const [key, alias] of [
    ['priorFixed', 'conditionalFixed'],
    ['priorHistory', 'conditionalHistory'],
  ]) {
    const c = earlier.comparisons[alias]
    assert.equal(models[key].hits[j], c.historyHits)
    assert.ok(Math.abs(models[key].meanLog - c.historyLogScore) < 1e-8)
  }
  const named = ['real', 'history', 'fixed', 'summary', 'localOnly', 'coarseOnly', 'quarterStep']
  const wins = (key) => expected.hits > models[key].hits[j] && expected.logScore > models[key].meanLog
  assert.equal(named.filter(wins).length, 7)
  const shuffles = model.order.slice(4)
  assert.equal(shuffles.length, 999)
  assert.ok(shuffles.every((key) => models[key].hits[j] < expected.hits))
  assert.equal(shuffles.filter(wins).length, 983)
})
