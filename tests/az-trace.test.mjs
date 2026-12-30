import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { hash } from '../scripts/clean-lock.mjs'
import { inputs } from '../scripts/score-clean.mjs'
import { R, rad } from '../src/catalog.ts'
import { day } from '../src/feed.ts'
import { occupancy } from '../src/novel.ts'
import { small } from '../src/novel-small.ts'

const read = (k) => JSON.parse(readFileSync('public/data/' + k + '.json'))
const result = read('az-trace')
const { issue, stages, cell, levels, normals, selected, vsRefitted: delta } = result
const close = (a, b) => assert(Math.abs(a - b) < 1e-11, [a, b].join(' vs '))
const change = (rows) => rows.reduce((s, r) => s + r.change, 0)

test('the Azerbaijan trace reproduces the published change in rank and the two isolated rank tests', () => {
  for (const [p, digest] of Object.entries(result.hashes)) assert.equal(hash(p), digest)
  const old = read('clean-switches').refitted.find((r) => r.id === result.event.id)
  assert.equal(old.change, 'lost')
  assert.equal(old.cell, cell.i)
  assert.equal(old.issue, issue.slice(0, 10))
  for (const k of Object.keys(delta)) close(old[k], delta[k])
  assert.equal(selected, read('clean-score').selected)
  assert.equal(stages.adaptive.rank, old.rank)
  for (const [k, v] of Object.entries(old.ranks)) assert.equal(stages[k].rank, v)
  for (const { rank, p, cut, logMargin } of Object.values(stages)) {
    close(Math.log(p / cut), logMargin)
    assert.equal(rank <= selected, logMargin >= 0)
  }
  assert(delta.peersRank <= selected && delta.localRank > selected)
  assert(stages.refitted.rank <= selected && stages.off.rank > selected)
  close(delta.local + delta.normalization, delta.logRatio)
  close(stages.adaptive.logMargin - stages.refitted.logMargin, delta.logRatio - delta.logCut)
})

test('each signed contribution matches the frozen weights and sums to its published log intensity change', () => {
  const { fixed, model } = read('clean-model')
  assert.equal(levels.length, 12)
  for (const [k, t] of levels.entries()) {
    assert.equal(t.fixed, fixed.level[k])
    assert.equal(t.adaptive, model.level[k])
    close(t.change, t.value * (t.adaptive - t.fixed))
  }
  assert.equal(normals.length, 4)
  for (const [j, d] of normals.entries()) {
    assert.deepEqual(
      d.terms.map((t) => t.component),
      ['offset', 'slope', 'curvature'],
    )
    for (const [k, t] of d.terms.entries()) {
      assert.equal(t.weight, model.shape[3 * j + k])
      close(t.change, t.weight * t.value)
    }
    close(d.change, change(d.terms))
    close(d.residual, (d.observed - d.expected) / Math.sqrt((j < 2 ? 2 : 1) + d.expected))
  }
  close(change(levels), delta.level)
  close(change(normals.slice(0, 2)), delta.historical)
  close(change(normals.slice(2)), delta.rolling)
  close(change(normals) + change(levels), delta.local)
  for (const d of normals.slice(2)) assert(d.ownOnly > 0 && d.peersOnly < 0 && d.change < 0)
})

test('past occupancy, activity windows and the later scoring location are separated at the UTC issue', () => {
  const { catalog, cells, small: bytes, clean } = inputs()
  const at = Date.parse(issue),
    from = Date.parse(result.rollingStart),
    until = Date.parse(result.rollingEndExclusive)
  assert.equal(until - from, 365 * day)
  assert.equal(at - until, 4 * day)
  const event = catalog.find((e) => e.id === result.event.id)
  assert.deepEqual(result.event, { ...event, time: new Date(event.time).toISOString() })
  assert(event.time >= at && event.time < at + day)
  assert.equal(cells.index(event.lat, event.lon), cell.i)
  const reports = [...catalog, ...small(bytes)].filter((e) => e.time < at).sort((a, b) => a.time - b.time)
  const counts = occupancy(cells, reports, from, until)
  const history = new Float32Array(clean.reporting)
  for (const j of [0, 1]) {
    assert.equal(history[10 * cell.i + 8 + j], normals[j].observed)
    assert.equal(counts[cell.i + j * cells.n], normals[j + 2].observed)
    for (const v of normals[j + 2].neighbors) assert.equal(counts[v.cell + j * cells.n], v.observed)
  }
  const neighbor = normals.slice(2).map((d) => d.neighbors.find((v) => v.cell === 59978))
  assert.deepEqual(
    neighbor.map((v) => v.observed),
    [2, 1],
  )
  const muted = neighbor[0].without + neighbor[1].without
  assert(muted > delta.rolling && muted < 0)
  const a = result.activity
  for (const w of a.windows) {
    const rows = reports.filter((e) => e.time >= at - w.days * day)
    assert.equal(w.sameCell, rows.filter((e) => cells.index(e.lat, e.lon) === cell.i).length)
    const nearby = rows.filter((e) => {
      const h =
        Math.sin((rad * (e.lat - cell.lat)) / 2) ** 2 +
        Math.cos(rad * cell.lat) * Math.cos(rad * e.lat) * Math.sin((rad * (e.lon - cell.lon)) / 2) ** 2
      return 2 * R * Math.asin(Math.sqrt(h)) <= 155
    })
    assert.equal(w.within155km, nearby.length)
    assert.equal(w.largeWithin155km, nearby.filter((e) => e.mag >= 4.8).length)
  }
  assert.equal(a.sources.length, 3)
  assert(
    a.sources.every(
      (s) => Date.parse(s.time) < at && Date.parse(s.time) >= at - 90 * day && s.cell !== cell.i,
    ),
  )
  close(1 - a.background / a.intensity, a.largeShare + a.smallShare)
})
