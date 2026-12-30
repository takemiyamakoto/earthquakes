import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test, { before } from 'node:test'
import { count, parseCatalog, prepare } from '../src/catalog.ts'
import { directionDetail, directionReport } from '../src/direction.ts'
import { comparison, loadTrial, names } from '../src/footprint.ts'
import { residualChanges } from '../src/residual.ts'
import { diagnoseResidual } from '../scripts/residual-diagnosis.mjs'
import { stableDetail, stableScores, stableSummary, stableTraining } from '../src/stable.ts'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const data = (name) => read('public/data/' + name)
/** Exact except for decimals, whose last digits can differ between processors. */
function same(a, b, at = 'changes') {
  if (a && b && typeof a === 'object' && typeof b === 'object') {
    assert.deepEqual(Object.keys(a).sort(), Object.keys(b).sort(), at)
    for (const key in a) same(a[key], b[key], at + '.' + key)
  } else if (typeof a === 'number' && typeof b === 'number' && !(Number.isInteger(a) && Number.isInteger(b)))
    assert.ok(Math.abs(a - b) < 1e-12, `${at}: ${a} vs ${b}`)
  else assert.equal(a, b, at)
}
const pairs = {
  stable: ['starting', 'starting'],
  'stable-residual': ['residual', 'residual'],
  'stable-frontier': ['frontier', 'frontier'],
  'stable-plain': ['stablePlain', 'noGeometry'],
  'stable-muted': ['stableMuted', 'muted'],
  'stable-fixed': ['stableFixed', 'fixed'],
  'stable-incremental': ['incremental', 'incremental'],
  'stable-stats': ['stats', 'depthOnly'],
  'stable-history': ['history', 'history'],
  'stable-direct': ['transportMuted', 'transportMuted'],
}

let trial
before(async (t) => {
  t.mock.method(globalThis, 'fetch', async (path) => new Response(data(path.split('/').pop())))
  const nodes = JSON.parse(data('model.json')).nodes
  prepare(nodes)
  trial = await loadTrial(parseCatalog(read('data/catalog.csv').toString(), nodes))
})

function checkPair(q, left, right, expected, leftLog, rightLog) {
  const { geometry: a, history: b, scores: s, ...sources } = comparison(trial, q)
  assert.deepEqual(sources, { left, right }, q)
  assert.equal(a, trial.maps[left], q)
  assert.equal(b, trial.maps[right], q)
  assert.deepEqual(s, expected, q)
  assert.equal(s.events, trial.events.length, q)
  const [name, other] = names(trial, q)
  assert.ok(name && other && name !== other, q)
  let hits = 0,
    otherHits = 0,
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
    otherHits += y
    gains += Number(x > y)
    losses += Number(x < y)
    log += Math.log(a.probability[i])
    otherLog += Math.log(b.probability[i])
  }
  assert.deepEqual(
    [hits, otherHits, gains, losses],
    [s.hits, s.historyHits, s.geometryOnly, s.historyOnly],
    q,
  )
  assert.ok(Math.abs(log / s.events - leftLog) < 1e-10, q)
  assert.ok(Math.abs(otherLog / s.events - rightLog) < 1e-10, q)
  assert.ok(Math.abs((log - otherLog) / s.events - s.gain) < 1e-10, q)
}

test('ten Stable comparisons and the transport check score exactly what the globe shows', () => {
  const { comparisons: c } = JSON.parse(data('stable-score.json'))
  const routes = Object.keys(trial.pairs).filter((q) => q.startsWith('stable'))
  assert.deepEqual(routes.sort(), Object.keys(pairs).sort())
  for (const [q, [right, key]] of Object.entries(pairs)) {
    checkPair(q, 'stable', right, c[key], c[key].logScore, c[key].historyLogScore)
    assert.equal(names(trial, q)[0], names(trial, 'stable')[0])
  }
  // Transport reuses the two controls on the right of these Stable comparisons.
  const { transportScore } = JSON.parse(data('direction-diagnosis.json'))
  assert.deepEqual(trial.stable.direction.transportScore, transportScore)
  checkPair(
    'transport',
    'residual',
    'transportMuted',
    transportScore,
    c.residual.historyLogScore,
    c.transportMuted.historyLogScore,
  )
  assert.deepEqual(names(trial, 'transport'), [
    names(trial, 'stable-residual')[1],
    names(trial, 'stable-direct')[1],
  ])
})

test('Stable cell details use the four archived planes of log adjustments', () => {
  const { effects } = trial.stable
  const bytes = data('stable-effects.bin')
  const cells = trial.maps.stable.layer.cells.n
  assert.equal(effects.length, 4 * cells)
  assert.equal(bytes.length, 4 * effects.length)
  assert.ok(effects.every((v, i) => v === bytes.readFloatLE(4 * i)))
  for (let j = 0; j < 4; j++) {
    const plane = effects.subarray(j * cells, (j + 1) * cells)
    const i = plane.reduce((best, v, k) => (Math.abs(v) > Math.abs(plane[best]) ? k : best), 0)
    const detail = stableDetail(trial, i)
    assert.doesNotMatch(detail, /undefined|NaN|Infinity/)
    assert.ok(detail.includes(count(trial.maps.stable.rank[i])))
    const pct = 100 * Math.expm1(plane[i])
    if (Math.abs(pct) >= 0.005)
      assert.ok(detail.replaceAll('−', '-').includes(pct.toFixed(2) + '%'), 'plane ' + j)
  }
})

test('Stable reports distinguish validation and replay, with working comparison and event links', () => {
  const { model, scores, direction } = trial.stable
  const training = stableTraining(trial)
  const board = stableSummary(trial, 'stable')
  const report = stableScores(trial)
  const summaries = Object.keys(pairs).map((q) => stableSummary(trial, q))
  assert.ok(summaries.every((s) => s.length > 0))
  for (const n of [model.validation.events, model.validation.hits, model.validation.combinedHits])
    assert.ok(training.includes(count(n)), count(n))
  const s = scores.comparisons.starting
  for (const [hits, log] of [
    [s.hits, s.logScore],
    [s.historyHits, s.historyLogScore],
  ]) {
    assert.ok(board.includes(count(hits)), count(hits))
    assert.ok([5, 6].some((digits) => board.replaceAll('−', '-').includes(log.toFixed(digits))))
  }
  const html = [training, report, ...summaries, directionReport(direction)].join('')
  assert.doesNotMatch(html, /undefined|NaN|Infinity/)
  const routes = new Set()
  const ids = new Map(trial.events.map((e) => [e.id, e]))
  for (const [, id, query] of html.matchAll(/href="#backtest(?:\/([^?"]+))?\?([^"]+)"/g)) {
    const q = new URLSearchParams(query.replaceAll('&amp;', '&')).get('compare')
    if (q) {
      assert.ok(Object.hasOwn(trial.pairs, q), q)
      routes.add(q)
    }
    if (id) assert.ok(ids.has(decodeURIComponent(id)), id)
  }
  for (const q of [...Object.keys(pairs), 'transport']) assert.ok(routes.has(q), q)
  const transport = comparison(trial, 'transport')
  for (const c of direction.cases.filter(
    (r) => r.full <= direction.selected !== r.directOnly <= direction.selected,
  )) {
    const e = ids.get(c.id)
    assert.equal(transport.geometry.layer.cells.index(e.lat, e.lon), c.cell)
    assert.notEqual(transport.geometry.layer.outcomes.get(e), transport.history.layer.outcomes.get(e))
    assert.ok(directionDetail(direction, c.cell).includes('#backtest/' + c.id + '?compare=transport'))
  }
})

test('all changes against Combined match ranked cells, event links and both projection orders', () => {
  const { changes, scores } = trial.stable
  same(diagnoseResidual('stable'), changes)
  const { stable, stableMuted, starting } = trial.maps
  const html = residualChanges(trial, 'stable')
  const changed = trial.events.filter((e) => stable.layer.outcomes.get(e) !== starting.layer.outcomes.get(e))
  assert.equal(changes.disagreements.length, changed.length)
  for (const e of changed) {
    const i = stable.layer.cells.index(e.lat, e.lon)
    const r = changes.disagreements.find((r) => r.id === e.id)
    assert.deepEqual(
      [r.cell, r.before, r.after, r.muted],
      [i, starting.rank[i], stable.rank[i], stableMuted.rank[i]],
    )
    assert.ok(html.includes('#backtest/' + e.id + '?compare=stable'))
  }
  const { all } = changes.samples
  assert.ok(Math.abs(all.geometryGain - scores.comparisons.muted.gain) < 1e-11)
  for (const r of Object.values(changes.samples))
    assert.ok(Math.abs(r.maskGain + r.intensityGain - r.gain) < 1e-11)
})
