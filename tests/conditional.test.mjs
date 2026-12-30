import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const dir = 'research/conditional/'
const read = path => readFileSync(new URL('../' + path, import.meta.url))
const sha = path => createHash('sha256').update(read(path)).digest('hex')
const result = name => JSON.parse(read(dir + 'results/' + name + '.json'))
const rules = JSON.parse(read(dir + 'design.json'))
const lock = result('freeze')
const model = result('model')
const score = result('score')

test('conditional maps, models, code and replay input match the freeze', () => {
  assert.equal(sha(dir + 'results/model.json'), lock.modelSha256)
  assert.equal(sha(dir + 'results/maps.bin'), lock.mapsSha256)
  assert.equal(sha(dir + 'design.json'), lock.designSha256)
  assert.equal(sha('data/catalog.csv'), lock.catalogSha256)
  for (const [file, hash] of Object.entries(lock.sourceSha256)) assert.equal(sha(file), hash, file)
  assert.equal(model.targetsAtIssue, 0)
  assert.equal(model.trainingThrough, rules.forecast.trainThrough)
  const end = model.folds.at(-1)
  assert.equal(end.issue, rules.forecast.issue)
  assert.equal(end.matched + end.eligibleStarts + end.staticEvents, 0)
  for (const [i, fold] of model.folds.entries()) {
    assert.equal(fold.issue, 2000 + 2 * i)
    if (fold.issue >= 2004) assert.equal(fold.historyThrough, fold.issue - 1)
    if (fold.issue < model.issue) assert.ok(fold.eligibleStarts > fold.matched && fold.matched > 0)
  }
})

test('both spaces share all 99 permuted fields and fitted gates can revert to history', () => {
  const permutations = model.order.slice(4, 103)
  assert.equal(permutations.length, rules.controls.permutations)
  assert.equal(new Set(permutations).size, permutations.length)
  for (let i = 4; i < 103; i++) {
    assert.equal(model.order[i], 'shuffle' + String(i - 3).padStart(2, '0'))
    assert.ok(model.changedDepthsByIssue[i].every((n, j) => n > 0 && n < model.folds[j + 2].geometryEvents))
  }
  for (const key of ['static', 'active']) {
    const arms = model[key]
    assert.equal(arms.length, model.order.length)
    assert.equal(arms[0].arm, arms[2].arm)
    assert.equal(arms[0].fingerprint, arms[3].fingerprint)
    assert.equal(new Set([arms[0], ...arms.slice(4, 103)].map(v => v.fingerprint)).size, 100)
    for (const [i, arm] of arms.entries()) {
      assert.equal(arm.fingerprint, model.static[i].fingerprint)
      assert.deepEqual(arm.base, arms[0].base)
      assert.deepEqual(arm.validation_events, arms[0].validation_events)
      assert.equal(arm.shares.length, 6)
      assert.ok(arm.coefficients.every(row => row.length === 16 && row.every(Number.isFinite)))
      for (const [a, b] of arm.shares) assert.ok(a >= 0 && b >= 0 && a + b <= 1)
    }
    const muted = arms[model.order.indexOf('muted')]
    assert.deepEqual(muted.shares, arms[0].shares)
    for (const [k, row] of muted.coefficients.entries()) {
      assert.deepEqual(row.slice(0, 10), arms[0].coefficients[k].slice(0, 10))
      assert.ok(row.slice(10).every(x => x === 0))
    }
  }
})

test('reconstruct conditional decision from each score and each sensitivity', () => {
  assert.equal(score.active.pooled.events, score.informativeStarts)
  assert.ok(score.informativeStarts < score.eligibleStarts)
  for (const key of ['static', 'active']) {
    const r = score[key]
    assert.deepEqual(r.areas, rules.areas)
    assert.deepEqual(r.selected, r.areas.map(a => Math.ceil(a * (key === 'static' ? model.cells : 100))))
    const { events, models, shuffle } = r.pooled
    assert.equal(events, r.years[2024].events + r.years[2025].events)
    const controls = model.order.slice(4, 103).map(n => models[n])
    const wins = getter => controls.filter(m => getter(m) < getter(models.real)).length
    assert.equal(wins(m => m.hits[2]), shuffle.hits[2].beaten)
    assert.equal(wins(m => m.meanLog), shuffle.meanLog.beaten)
    assert.equal(shuffle.beatenBoth, controls.filter(m =>
      m.hits[2] < models.real.hits[2] && m.meanLog < models.real.meanLog).length)
    const samples = [r.pooled, r.years[2024], r.years[2025], ...r.omitSector, r.regularDepth]
    if (key === 'static') samples.push(r.firstPerMonth, r.independent)
    let pass = wins(m => m.hits[2]) >= 95 && wins(m => m.meanLog) >= 95
    for (const name of ['history', 'fixed', 'shuffleMedian']) {
      const get = s => s.models[name] ?? {
        hits: s.shuffle.hits.map(d => d.median), meanLog: s.shuffle.meanLog.median,
      }
      const areaWins = models.real.hits.filter((h, i) => h > get(r.pooled).hits[i]).length
      const ok = areaWins >= 4 && samples.every(s =>
        s.models.real.hits[2] > get(s).hits[2] && s.models.real.meanLog > get(s).meanLog)
      assert.equal(r.consistency[name].pass, ok)
      pass &&= ok
    }
    assert.equal(r.consistentWin, pass)
  }
})
