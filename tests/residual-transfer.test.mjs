// The Transfer experiment finished after the Residual lock. Keep its static
// comparison outside the frozen count. The conditional follow-up task differs.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const dir = 'research/transfer/results/'
const json = (name) => JSON.parse(read(dir + name + '.json'))

test('later Transfer results use the same static catalog, area, dates and mean log score', () => {
  const earlier = JSON.parse(read('public/data/residual-score.json'))
  const lock = json('freeze')
  const model = json('model')
  const { pooled, areas } = json('score').static
  const r = earlier.comparisons.starting
  assert.equal(lock.catalogSha256, earlier.catalogSha256)
  for (const [name, hash] of [
    ['model.json', lock.modelSha256],
    ['maps.bin', lock.mapsSha256],
  ]) {
    assert.equal(
      createHash('sha256')
        .update(read(dir + name))
        .digest('hex'),
      hash,
    )
  }
  assert.deepEqual(
    [model.issue, model.trainingThrough, model.targetsAtIssue, model.cells, pooled.events],
    [2024, 2023, 0, r.cells, r.events],
  )
  const j = areas.indexOf(r.area)
  assert.ok(j >= 0)
  const { models } = pooled
  for (const k of ['directionalHistory', 'directionalFixed']) {
    assert.equal(models[k].hits[j], earlier.comparisons[k].historyHits)
    assert.ok(Math.abs(models[k].meanLog - earlier.comparisons[k].historyLogScore) < 1e-8)
  }
  assert.deepEqual(model.order.slice(0, 4), ['real', 'history', 'fixed', 'summary'])
  const shuffles = model.order.slice(4)
  assert.equal(shuffles.length, 999)
  const win = (k) => r.hits > models[k].hits[j] && r.logScore > models[k].meanLog
  const named = [...model.order.slice(0, 4), 'coarseOnly', 'localOnly', 'quarterStep']
  assert.ok(named.every(win))
  assert.ok(shuffles.every((k) => r.hits > models[k].hits[j]))
  assert.equal(shuffles.filter(win).length, 979)
})
