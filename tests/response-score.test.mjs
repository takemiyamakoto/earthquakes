import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { recorder, staticReport, study } from '../scripts/score-response.mjs'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const earlier = ['constant', 'learning', 'radial', 'muted', 'local', 'flex']
const controls = ['plain', 'frozen', 'isotropic', 'combinedDaily', ...earlier]
const maps = () => {
  const response = Float64Array.of(0.45, 0.45, 0.1)
  const other = Float64Array.of(0.25, 0.65, 0.1)
  return { response, ...Object.fromEntries(controls.map((k) => [k, k === 'plain' ? response : other])) }
}
function issue(date, cells) {
  const time = Date.parse(date)
  const events = cells.map((lon, j) => ({ time: time + j, id: date + '/' + j, lat: 0, lon, mag: 4.8 }))
  return { time, cells, events }
}
test('response scores daily ties by index, pairs whole months and preserves event ranks', () => {
  const a = recorder(3, new Set(['2024-01-01/1']))
  a.score(issue('2024-01-01', [0, 0, 2]), maps())
  a.score(issue('2024-01-02', [0]), maps())
  a.score(issue('2024-02-01', [1, 2]), maps())
  const s = study(a)
  assert.deepEqual(study(a), s)
  assert.equal(s.all.events, 6)
  assert.equal(s.all.response.hits, 3)
  assert.equal(s.all.constant.hits, 1)
  assert(Math.abs(6 * s.all.response.log - 4 * Math.log(0.45) - 2 * Math.log(0.1)) < 1e-12)
  assert.equal(s.first.events, 4)
  assert.equal(s.first.response.hits, 1)
  assert.equal(s.withoutTen.events, 5)
  assert.equal(s.withoutTen.response.hits, 2)
  assert.deepEqual(s.comparisons.plain.log, [0, 0])
  assert.equal(s.examples.plain.logGain, null)
  for (const k of controls.filter((k) => k !== 'plain')) {
    const pair = s.comparisons[k],
      x = s.examples[k]
    assert.equal(pair.gained, 3)
    assert.equal(pair.lost, 1)
    assert.deepEqual(pair.hitRate, [-0.5, 0.75])
    assert.equal(x.gained.id, '2024-01-01/0')
    assert.equal(x.gained.rank, 1)
    assert.equal(x.gained.otherRank, 2)
    assert.equal(x.lost.issue, '2024-02-01')
    assert.equal(x.lost.rank, 2)
    assert.equal(x.lost.otherRank, 1)
    assert(x.logGain.logRatio > 0 && x.logLoss.logRatio < 0)
  }
})

test('response rejects invalid distributions and issue times before saving a row', () => {
  const a = recorder(3, new Set()),
    f = issue('2024-01-01', [0])
  for (const bad of [
    [0.4, 0.6, 0],
    [0.5, 0.6, 0.1],
    [0.5, 0.5],
    [NaN, 0.5, 0.5],
  ]) {
    assert.throws(() => a.score(f, { ...maps(), frozen: Float64Array.from(bad) }))
  }
  assert.throws(() => a.score(issue('2023-12-31', [0]), maps()), /Outside replay/)
  f.events[0].time--
  assert.throws(() => a.score(f, maps()), /outside issue/)
  assert.equal(a.rows.length, 0)
})

test('static comparisons count strict wins and separate shuffle controls', () => {
  const zero = staticReport({ events: 6382, response: { hits: 0, log: -100 } })
  assert.equal(zero.count, 86)
  assert.equal(zero.shuffles.count, 4104)
  assert.equal(zero.models.starting.hits, 5713)
  assert.equal(zero.models.stable.hits, 5700)
  assert.equal(zero.bothWins, 0)
  const tied = staticReport({ events: 6382, response: { hits: zero.bestHits, log: zero.bestLog } })
  assert(tied.bothWins < tied.count)
  assert.throws(() => staticReport({ events: 10, response: { hits: 0, log: -100 } }))
})

test('archived response replay matches the original daily controls and the published samples', () => {
  const out = JSON.parse(read('public/data/response-score.json'))
  const prior = JSON.parse(read('public/data/fixed-losses.json'))
  const { all, first, withoutTen, comparisons, examples } = out.replay
  assert.equal(out.history, 27507)
  assert.equal(out.selected, 3667)
  assert.equal(all.events, 6382)
  assert.equal(first.events, 4175)
  assert.equal(withoutTen.events, 3406)
  assert.equal(Object.keys(comparisons).length, controls.length)
  for (const [name, digest] of Object.entries({ ...out.inputsSha256, ...out.codeSha256 }))
    assert.equal(createHash('sha256').update(read(name)).digest('hex'), digest, name)
  assert.deepEqual(out.static, staticReport(all))
  const [a, b] = [out.years[2024], out.years[2025]]
  assert.equal(a.events + b.events, all.events)
  for (const k of ['response', ...controls]) {
    assert.equal(all[k].hits, a[k].hits + b[k].hits)
    assert(Math.abs(all[k].log - (a[k].log * a.events + b[k].log * b.events) / all.events) < 1e-10)
    if (earlier.includes(k)) {
      assert.equal(all[k].hits, prior.tally[k].hits)
      assert(Math.abs(all[k].log - prior.tally[k].log) < 1e-10)
    }
    if (k === 'response') continue
    const c = comparisons[k]
    assert.equal(all.response.hits - all[k].hits, c.gained - c.lost)
    assert(c.hitRate[0] <= c.hitRate[1] && c.log[0] <= c.log[1])
    for (const key of ['gained', 'lost']) {
      const example = examples[k][key]
      assert.equal(Boolean(example), c[key] > 0)
      if (example) {
        assert.equal(example.rank <= out.selected, key === 'gained')
        assert.equal(example.otherRank <= out.selected, key === 'lost')
        assert(/^202[45]-/.test(example.issue))
      }
    }
  }
})
