import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { reports, day } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'

const read = (f) => readFileSync(new URL('../' + f, import.meta.url))
const audit = JSON.parse(read('public/data/deformation-audit.json'))
const scores = JSON.parse(read('public/data/response-score.json')).replay
const { groups, area, swaps, examples, selected } = audit
const close = (a, b) => assert(Math.abs(a - b) < 1e-8, [a, b].join(' vs '))

test('the deformation audit accounts for both sides of daily area swaps', () => {
  for (const [f, digest] of Object.entries(audit.sha256))
    assert.equal(createHash('sha256').update(read(f)).digest('hex'), digest)
  assert.equal(area.days, (Date.parse(audit.endExclusive) - Date.parse(audit.start)) / day)
  assert.equal(selected, Math.ceil(0.05 * audit.cells))
  assert.equal(area.selected.count, selected * area.days)
  assert.equal(area.near.count, 200 * area.days)
  assert.equal(swaps.length, area.daysWithSwaps)
  assert.equal(swaps.length, new Set(swaps.map((d) => d.issue)).size)
  assert(swaps.every((d) => d.swaps > 0 && d.issue >= audit.start && d.issue < audit.endExclusive))
  assert.equal(area.totalSwaps, swaps.reduce((n, d) => n + d.swaps, 0))
  assert.equal(area.maxDailySwaps, Math.max(...swaps.map((d) => d.swaps)))
  assert.equal(area.exited.count, area.totalSwaps)
  assert.equal(area.entered.count, area.totalSwaps)
  for (const r of [...Object.values(groups), area.selected, area.near, area.entered, area.exited]) {
    assert(r.count >= r.reached && r.reached >= r.direct && r.reached >= r.changed)
    assert(r.changed >= r.atLeastTenthPct && r.atLeastTenthPct >= r.atLeastOnePct)
    assert(r.meanRecentShare >= 0 && r.meanRecentShare <= 1)
  }
})

test('the original hit tie and its log gain reconcile across first reports and repeats', () => {
  for (const k of ['all', 'first']) {
    const g = groups[k], s = scores[k]
    assert.equal(g.count, s.events)
    assert.equal(g.hits, s.response.hits)
    assert.equal(g.frozenHits, s.frozen.hits)
    close(g.meanLogGain, s.response.log - s.frozen.log)
    close(g.totalLogGain, s.events * (s.response.log - s.frozen.log))
  }
  assert.equal(groups.all.gained, scores.comparisons.frozen.gained)
  assert.equal(groups.all.lost, scores.comparisons.frozen.lost)
  assert.equal(groups.nearMisses.changed, 0)
  assert(groups.first.meanLogGain < 0 && groups.repeats.meanLogGain > 0 && groups.all.meanLogGain > 0)
  for (const [all, a, b] of [['all', 'first', 'repeats'], ['near', 'nearHits', 'nearMisses']]) {
    for (const key of ['count', 'reached', 'direct', 'changed', 'movedRanks', 'hits', 'frozenHits'])
      assert.equal(groups[all][key], groups[a][key] + groups[b][key])
    close(groups[all].totalLogGain, groups[a].totalLogGain + groups[b].totalLogGain)
  }
})

test('near-cutoff examples are real reports and split local and cutoff effects exactly', () => {
  const events = new Map(reports(read('data/catalog.csv').toString()).map((e) => [e.id, e]))
  const cells = new Cells(240)
  for (const [name, e] of Object.entries(examples)) {
    assert(e, name)
    const event = events.get(e.id)
    assert.equal(e.issue, new Date(Math.round(event.time * day)).toISOString().slice(0, 10))
    assert.equal(e.cell, cells.index(event.lat, event.lon))
    assert.deepEqual([e.lat, e.lon, e.mag], [event.lat, event.lon, event.mag])
    assert.equal(e.rank <= selected, e.frozenRank <= selected)
    if (name.endsWith('Hit')) assert(e.rank <= selected)
    if (name.endsWith('Miss')) assert(e.rank > selected)
    if (name.includes('Changed')) assert(Math.abs(e.localPct) > 1e-9)
    close(e.logGain, Math.log1p(e.localPct / 100))
    close(e.logGain, e.log - e.frozenLog)
    close((100 + e.marginPct) / (100 + e.frozenMarginPct), (100 + e.localPct) / (100 + e.cutoffPct))
  }
  assert.equal(examples.tiedMiss.marginPct, 0)
  assert(Math.abs(examples.largestNearChange.frozenRank - selected - 0.5) < 100)
})
