import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'

const read = (file) => readFileSync(new URL('../research/footprint/network/' + file, import.meta.url))
const sha = (data) => createHash('sha256').update(data).digest('hex')
const model = JSON.parse(read('network-model.json'))
const lock = JSON.parse(read('network-lock.json'))
const scores = JSON.parse(read('network-score.json'))

test('network selection uses earlier years and identical validation targets', () => {
  assert.deepEqual(model.trainingIssues, [2002, 2004, 2006, 2008, 2010, 2012, 2014])
  assert.deepEqual(model.validationIssues, [2016, 2018, 2020, 2022])
  assert.equal(model.trainingTargetsAtIssue, 0)
  const ref = model.maps.activity.validation[0].periods
  for (const [name, fit] of Object.entries(model.maps)) {
    assert.equal(fit.reference, name === 'incremental' ? 'fixed' : 'history')
    assert.ok(fit.coefficients.slice(fit.features).every((c) => c === 0))
    const best = fit.validation[fit.selected]
    assert.equal(fit.eligible, best.stable)
    for (const key of ['strength', 'boundary', 'updates']) assert.equal(best[key], fit[key])
    for (const trial of fit.validation) {
      assert.equal(trial.total.events, model.validationTargets)
      for (const [i, period] of trial.periods.entries()) {
        assert.equal(period.events, ref[i].events)
        if (fit.reference === 'history') assert.equal(period.history, ref[i].history)
        else {
          const fixed = model.maps.fixed
          assert.equal(period.history, fixed.validation[fixed.selected].periods[i].hits)
        }
      }
      const net = (x) => x.hits - x.history
      const wins = trial.periods.filter((x) => x.log > 0 && net(x) > 0).length
      const stable =
        wins >= 3 &&
        net(trial.total) > 0 &&
        trial.total.log > 0 &&
        [...trial.sectors, ...trial.periods].every((x) => net(trial.total) > net(x) && trial.total.log > x.log)
      assert.equal(trial.stable, stable)
      if (stable) {
        assert.ok(best.stable)
        assert.ok(best.criterion >= trial.criterion)
      }
    }
  }
})

test('network scores agree with the map order and the frozen history bytes', () => {
  const bytes = read('network.bin')
  const { cells, events } = scores.againstHistory
  assert.equal(sha(bytes), lock.mapsSha256)
  assert.equal(sha(read('network-model.json')), lock.modelSha256)
  for (const key of Object.keys(lock)) assert.deepEqual(lock[key], scores[key])
  const map = (name) => {
    const i = model.order.indexOf(name)
    assert.ok(i >= 0)
    return bytes.subarray(i * cells * 4, (i + 1) * cells * 4)
  }
  const history = readFileSync(new URL('../public/data/footprint.bin', import.meta.url)).subarray(cells * 4)
  assert.ok(history.equals(map('history')))
  for (const [name, left, right] of [
    ['againstHistory', 'trained', 'history'],
    ['againstConstantDepth', 'trained', 'fixed'],
    ['againstLocal', 'trained', 'local'],
    ['againstActivity', 'trained', 'activity'],
    ['constantAgainstHistory', 'fixed', 'history'],
    ['activityAgainstHistory', 'activity', 'history'],
    ['incrementalAgainstHistory', 'incremental', 'history'],
    ['incrementalAgainstConstantDepth', 'incremental', 'fixed'],
  ]) {
    const score = scores[name]
    assert.equal(score.mapSha256, sha(Buffer.concat([map(left), map(right)])))
    assert.equal(score.events, events)
    assert.equal(score.hits - score.historyHits, score.geometryOnly - score.historyOnly)
    assert.equal(score.hits + score.misses, events)
    assert.equal(score.bootstrap.draws, 2000)
  }
})

test('the reported three-hit edge comes from repeats in one cell on 14 June', () => {
  const grid = new Cells(model.bands)
  const bytes = read('network.bin')
  const selected = (name) => {
    const offset = grid.n * model.order.indexOf(name)
    const p = Array.from({ length: grid.n }, (_, i) => bytes.readFloatLE((offset + i) * 4))
    return new Set(Array.from(p.keys()).sort((i, j) => p[j] - p[i] || i - j).slice(0, scores.againstHistory.selected))
  }
  const fixed = selected('fixed')
  const incremental = selected('incremental')
  const catalog = readFileSync(new URL('../data/catalog.csv', import.meta.url), 'utf8')
  assert.equal(sha(catalog), scores.catalogSha256)
  const changes = new Map()
  for (const row of catalog.trimEnd().split('\n').slice(1)) {
    const [id, time, lat, lon, , mag] = row.split(',', 6)
    if (!/^202[45]-/.test(time) || Number(mag) < 4.8) continue
    const i = grid.index(Number(lat), Number(lon))
    const change = Number(incremental.has(i)) - Number(fixed.has(i))
    if (!change) continue
    const key = i + '/' + time.slice(0, 7)
    if (!changes.has(key)) changes.set(key, { change, ids: [] })
    changes.get(key).ids.push(id)
  }
  const groups = [...changes.values()]
  assert.equal(groups.reduce((n, g) => n + g.change, 0), 0)
  assert.equal(groups.reduce((n, g) => n + g.change * g.ids.length, 0), 3)
  assert.equal(groups.filter((g) => g.ids.length > 1).length, 1)
  assert.deepEqual(changes.get('14804/2025-06'), {
    change: 1,
    ids: ['us6000qk7h', 'us6000qk90', 'us6000qk9a', 'us6000qkc5'],
  })
})
