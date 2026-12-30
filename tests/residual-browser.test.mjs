import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test, { before } from 'node:test'
import { count, parseCatalog, prepare } from '../src/catalog.ts'
import { comparison, loadTrial } from '../src/footprint.ts'
import {
  combinedReport,
  residualChanges,
  residualDetail,
  residualScores,
  residualSummary,
  residualTraining,
} from '../src/residual.ts'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const data = (name) => read('public/data/' + name)
const pairs = {
  residual: ['starting', 'starting'],
  'residual-frontier': ['frontier', 'frontier'],
  'residual-fixed': ['residualFixed', 'fixed'],
  'residual-plain': ['residualPlain', 'noGeometry'],
  'residual-muted': ['muted', 'muted'],
  'residual-incremental': ['incremental', 'incremental'],
  'residual-stats': ['stats', 'depthOnly'],
  'residual-history': ['history', 'history'],
}

let trial
before(async (t) => {
  t.mock.method(globalThis, 'fetch', async (path) => new Response(data(path.split('/').pop())))
  const nodes = JSON.parse(data('model.json')).nodes
  prepare(nodes)
  trial = await loadTrial(parseCatalog(read('data/catalog.csv').toString(), nodes))
})

test('all eight Residual comparisons score the probabilities and selections shown on the globe', () => {
  const { comparisons } = JSON.parse(data('residual-score.json'))
  const queries = Object.keys(trial.pairs).filter((q) => q.startsWith('residual'))
  assert.deepEqual(queries.sort(), Object.keys(pairs).sort())
  for (const [q, [right, key]] of Object.entries(pairs)) {
    const { geometry: a, history: b, scores: s } = comparison(trial, q)
    assert.equal(a, trial.maps.residual, q)
    assert.equal(b, trial.maps[right], q)
    assert.deepEqual(s, comparisons[key], q)
    assert.equal(s.events, trial.events.length)
    let hits = 0,
      other = 0,
      gains = 0,
      losses = 0,
      log = 0,
      otherLog = 0
    for (const e of trial.events) {
      const i = a.layer.cells.index(e.lat, e.lon)
      const x = a.layer.selected[i],
        y = b.layer.selected[i]
      assert.equal(a.layer.outcomes.get(e), Boolean(x), q)
      assert.equal(b.layer.outcomes.get(e), Boolean(y), q)
      hits += x
      other += y
      gains += Number(x > y)
      losses += Number(x < y)
      log += Math.log(a.probability[i])
      otherLog += Math.log(b.probability[i])
    }
    assert.deepEqual([hits, other, gains, losses], [s.hits, s.historyHits, s.geometryOnly, s.historyOnly], q)
    assert.ok(Math.abs(log / s.events - s.logScore) < 1e-10, q)
    assert.ok(Math.abs(otherLog / s.events - s.historyLogScore) < 1e-10, q)
    assert.ok(Math.abs((log - otherLog) / s.events - s.gain) < 1e-10, q)
  }
})

test('the four cell adjustments use the signed log shifts before normalization', () => {
  const {
    effects,
    diagnosis: { cells },
  } = trial.residual
  const bytes = data('residual-effects.bin')
  assert.equal(effects.length, cells * 4)
  assert.ok(effects.every((v, i) => v === bytes.readFloatLE(4 * i)))
  // Inspect a conspicuous value in each plane, including its sign and units.
  const labels = ['Intensity correction', 'Ranking correction', 'Intensity from 3D', 'Ranking score from 3D']
  for (const [j, label] of labels.entries()) {
    const plane = effects.subarray(j * cells, (j + 1) * cells)
    const i = plane.reduce((best, v, k) => (Math.abs(v) > Math.abs(plane[best]) ? k : best), 0)
    const pct = 100 * Math.expm1(plane[i])
    const detail = residualDetail(trial, i)
    const formatted = (pct > 0 ? '+' : '') + pct.toFixed(2) + '%'
    assert.ok(detail.includes(label + '</span><b>' + formatted + '</b>'), label)
    for (const name of ['muted', 'residualPlain', 'residual', 'starting'])
      assert.ok(detail.includes('#' + count(trial.maps[name].rank[i])), name)
    assert.doesNotMatch(detail, /undefined|NaN/)
  }
})

test('the board separates validation from replay and links scored examples to the right maps', () => {
  const { model, scores, diagnosis } = trial.residual
  const training = residualTraining(trial)
  const board = residualSummary(trial, 'residual')
  const report = residualScores(trial)
  const combined = combinedReport(trial)
  assert.doesNotMatch(training + board + report + combined, /undefined|NaN/)
  for (const n of [
    model.trainingEvents,
    model.validation.hits,
    model.validation.combinedHits,
    model.refitEvents,
  ])
    assert.ok(training.includes(count(n)))
  const c = scores.comparisons
  const values = (hits, log) => '<td>' + count(hits) + '</td><td>' + log.toFixed(6) + '</td>'
  assert.ok(board.includes(values(c.starting.hits, c.starting.logScore)))
  for (const key of ['starting', 'frontier', 'noGeometry'])
    assert.ok(board.includes(values(c[key].historyHits, c[key].historyLogScore)))
  for (const q of Object.keys(pairs)) {
    assert.ok(report.includes('href="#backtest?compare=' + q + '"'), q)
    assert.ok(residualSummary(trial, q).length, q)
  }
  const { wins, count: total } = scores.groups.baselines
  assert.ok(report.includes(wins + ' of ' + total))
  const example = (html, q, e) => {
    assert.ok(html.includes('#backtest/' + e.id + '?compare=' + q))
    const event = trial.events.find((row) => row.id === e.id)
    assert.equal(trial.maps.residual.layer.cells.index(event.lat, event.lon), e.cell)
  }
  const { gained, lost } = scores.examples.starting
  for (const e of [gained, lost]) if (e) example(report, 'residual', e)
  for (const key of ['largestGain', 'largestLoss', 'largestLogLoss'])
    example(combined, 'frontier-initial', diagnosis.examples[key])
  for (const term of ['gain', 'maskGain', 'intensityGain'])
    assert.ok(combined.includes(diagnosis.samples.all[term].toFixed(6)))
})

test('each disagreement links to its event and decompositions add up to the frozen differences', () => {
  const html = residualChanges(trial)
  const {
    changes: { samples: s, disagreements, swaps },
    scores,
  } = trial.residual
  const { residual, starting, muted } = trial.maps
  const cells = residual.layer.cells
  const selection = (map) => map.layer.selected
  const changed = trial.events.filter(
    (e) => residual.layer.outcomes.get(e) !== starting.layer.outcomes.get(e),
  )
  assert.equal(
    swaps,
    selection(residual).reduce((n, v, i) => n + Number(v && !selection(starting)[i]), 0),
  )
  assert.equal(disagreements.length, changed.length)
  for (const e of changed) {
    const row = disagreements.find((x) => x.id === e.id)
    const i = cells.index(e.lat, e.lon)
    assert.deepEqual(
      [row.cell, row.before, row.after, row.muted],
      [i, starting.rank[i], residual.rank[i], muted.rank[i]],
    )
    assert(html.includes('#backtest/' + e.id + '?compare=residual'))
  }
  const close = (a, b) => assert.ok(Math.abs(a - b) < 1e-11)
  close(s.all.gain, scores.comparisons.starting.gain)
  close(s.all.geometryGain, scores.comparisons.muted.gain)
  for (const row of Object.values(s)) close(row.maskGain + row.intensityGain, row.gain)
  for (const group of [
    [s.first, s.repeats],
    [s.bothHit, s.bothMiss, s.changed],
  ]) {
    assert.equal(
      group.reduce((n, row) => n + row.events, 0),
      s.all.events,
    )
    close(group.reduce((n, row) => n + row.events * row.gain, 0) / s.all.events, s.all.gain)
  }
})
