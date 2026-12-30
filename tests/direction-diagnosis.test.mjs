import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'
import { depthCounts, shiftedRank } from '../scripts/direction-diagnosis.mjs'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const data = (name) => read('public/data/' + name)
const d = JSON.parse(data('direction-diagnosis.json'))
const prior = JSON.parse(data('residual-score.json')).comparisons
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const close = (a, b) => assert.ok(Math.abs(a - b) < 1e-10, a + ' vs ' + b)
const sum = (xs, f) => xs.reduce((s, x) => s + f(x), 0)

test('support counts omit default depths and use the archived period and dateline convention', () => {
  const grid = new Cells(12)
  const catalog = [
    'time,latitude,longitude,depth,mag,id',
    '1972-12-31,0,180,20,4,a',
    '1973-01-01,0,180,20,4,b',
    '2023-12-31,0,-180,9.99,4,c',
    ...['', -1, 5, 10, 33, 35, 100, 600, 701].map((z, i) => '2010-01-01,0,-180,' + z + ',4,x' + i),
  ].join('\n')
  const depths = depthCounts(catalog, grid)
  assert.equal(depths[grid.index(0, 180)], 2)
  assert.equal(
    sum(depths, (v) => v),
    2,
  )
  assert.throws(() => depthCounts(catalog + '\n2024-01-01,0,0,12,5,d', grid), /replay event/)
})

test('raw score shifts and the changed cutoff preserve the published selections', () => {
  const p = [0.7, 0.2, 0.1]
  const { cutoff, rank } = shiftedRank(p, [0, Math.log(0.4), 0], 2)
  close(cutoff, 0.1)
  assert.deepEqual([...rank], [1, 3, 2])
  const b = d.boundary
  assert.deepEqual(b.combined, { cells: d.selected, hits: prior.starting.historyHits })
  assert.deepEqual(b.residual, { cells: d.selected, hits: prior.starting.hits })
  assert.ok(b.shiftOnly.cells < d.selected && b.cutoffOnly.cells > d.selected)
  assert.equal(b.shiftOnly.hits - b.combined.hits, -11)
  assert.equal(b.residual.hits - b.shiftOnly.hits, 8)
  const movement = Math.log(b.correctedCutoff / b.priorCutoff)
  for (const c of d.cases) {
    close(c.priorLogMargin + c.logShift - movement, c.shiftedLogMargin)
    assert.equal(c.priorRank <= d.selected, c.combined <= d.selected)
    assert.equal(c.shiftedRank <= d.selected, c.full <= d.selected)
    assert.equal(c.shiftedLogMargin >= 0, c.full <= d.selected)
  }
  const lost = d.cases.filter((c) => c.full > d.selected && c.combined <= d.selected)
  const gained = d.cases.filter((c) => c.full <= d.selected && c.combined > d.selected)
  assert.equal(
    sum(lost, (c) => c.events),
    prior.starting.historyOnly,
  )
  assert.equal(
    sum(gained, (c) => c.events),
    prior.starting.geometryOnly,
  )
  assert.ok([...lost, ...gained].every((c) => c.events === c.months && c.priorLogMargin + c.logShift < 0))
  assert.ok(gained.some((c) => c.logShift === 0))
})

test('the directional pair uses the first ablation and the same replay as all prior comparisons', () => {
  const { transportScore: s, sources, comparisons: c } = d
  const ablations = data('residual-ablations.bin')
  const width = d.cells * 4
  assert.equal(ablations.length, 2 * width)
  assert.equal(sha(ablations), sources.ablations)
  assert.equal(sha(data('residual.bin')), sources.maps)
  assert.equal(sha(read('research/footprint/network/network.bin')), sources.network)
  assert.equal(s.catalogSha256, prior.starting.catalogSha256)
  assert.equal(
    sha(Buffer.concat([data('residual.bin').subarray(0, width), ablations.subarray(0, width)])),
    s.mapSha256,
  )
  for (const [a, b] of [
    [s, c.transportWithDirect.all],
    [s.firstPerMonth, c.transportWithDirect.first],
    [s.withoutTen, c.transportWithDirect.withoutTen],
  ]) {
    assert.equal(a.events, b.events)
    assert.equal(a.hits - a.historyHits, b.hits)
    close(a.gain, b.gain)
  }
  for (const v of Object.values(c)) {
    assert.equal(v.added.cells, v.removed.cells)
    assert.equal(v.added.events - v.removed.events, v.all.hits)
    assert.equal(v.added.events + v.removed.events, v.changed.events)
    for (const key of ['events', 'hits', 'nats']) close(v.all[key], v.first[key] + v.repeats[key])
  }
  for (const k of ['all', 'first', 'repeats']) {
    close(
      c.transportWithDirect[k].nats + c.directAlone[k].nats,
      c.transportAlone[k].nats + c.directWithTransport[k].nats,
    )
    close(
      sum(d.support, (bin) => bin[k].nats),
      c.transportWithDirect[k].nats,
    )
    assert.equal(
      sum(d.support, (bin) => bin[k].events),
      c.transportWithDirect[k].events,
    )
  }
  close(c.transportWithDirect.all.gain + c.directAlone.all.gain, prior.muted.gain)
  close(c.connectedVsLocal.all.gain, prior.networkLocal.gain - prior.network.gain)
  const { largest, withoutLargest } = d.transportLoss
  close(largest.transportNats + withoutLargest.all.nats, c.transportWithDirect.all.nats)
  assert.equal(largest.events + withoutLargest.all.events, d.events)
  assert.equal(d.earlier.issues.at(-1), 2022)
  close(
    sum(d.earlier.pairs, (r) => r.gain * r.events),
    d.earlier.connectedVsLocal.gain * d.earlier.connectedVsLocal.events,
  )
})
