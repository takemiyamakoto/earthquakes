import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync, existsSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { Cells } from '../src/outlook.ts'
import { day, reports } from '../src/feed.ts'
import { firstIssue } from '../src/learning.ts'
import { end } from '../src/novel-replay.ts'
import { verify } from '../scripts/novel-lock.mjs'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const json = (k) => JSON.parse(read('public/data/' + k + '.json'))
const bytes = (k) => Uint8Array.from(read('public/data/' + k + '.bin')).buffer
test(
  'the update has the correct direction for compatible objectives and shrinks conflicting ones',
  {
    skip: !existsSync('.cache/footprint/history.csv') && 'requires the historical training cache',
  },
  async () => {
    const { consensus, update } = await import('../scripts/novel-update.mjs')
    const g = [1, 2, 3, 4].map((x) => [x, ...Array(11).fill(0)])
    assert(consensus(g, g).slopes.every((v) => v > 0))
    g[0][0] = -1
    assert(consensus(g, g).shape.every((x) => Math.abs(x) < 1e-9))
    assert.throws(() => update('test'))
  },
)
test('the locked field uses only the pre-2024 training tables and a common static-shape control', () => {
  verify()
  const m = json('novel-model')
  assert.equal(m.targets, 65251)
  assert.equal(m.through, 2023)
  assert.equal(m.second.rule.n, 40586)
  assert.equal(m.second.total.first.events, 16857)
  assert.equal(m.second.total.all.events, 24665)
  assert.equal(m.fitted.first, 42946)
  assert.equal(m.fitted.n, m.targets)
  assert.deepEqual(m.rules.novel.shape, m.fitted.shape)
  assert.deepEqual({ ...m.rules.novel, shape: Array(12).fill(0) }, m.rules.rigid)
  assert(m.fitted.slopes.every((x) => x > 0))
  assert(Math.abs(m.fitted.weights.reduce((a, b) => a + b) - 1) < 1e-10)
  assert.equal(m.trainingHistory, json('novel-small').inputsSha256['.cache/footprint/history.csv'])
})
test('the field replay accounts for every switch, including repeated and default-depth observations', () => {
  const result = json('novel-score'),
    old = json('response-score')
  for (const [path, hash] of Object.entries(result.hashes))
    assert.equal(createHash('sha256').update(read(path)).digest('hex'), hash)
  for (const sample of ['first', 'all', 'withoutTen']) {
    const { scores, comparisons } = result[sample]
    for (const [key, score] of Object.entries(old.replay[sample])) assert.deepEqual(scores[key], score)
    for (const [key, c] of Object.entries(comparisons)) {
      assert.equal(c.gained - c.lost, scores.novel.hits - scores[key].hits)
      assert(c.log[0] <= c.log[1] && c.hitRate[0] <= c.hitRate[1])
    }
    const flips = result.flips.filter((f) => sample === 'all' || (sample === 'first' ? f.first : !f.ten))
    for (const side of ['gained', 'lost'])
      assert.equal(flips.filter((f) => f.change === side).length, comparisons.still[side])
  }
  assert.equal(result.first.scores.events, result.eligible.scores.events)
  assert.equal(Object.keys(result.staticFirst).length, 115)
  assert.equal(
    result.all.scores.novel.hits,
    result.years[2024].all.novel.hits + result.years[2025].all.novel.hits,
  )
})
test('joint attribution leaves the locked scores unchanged and accounts for every event', () => {
  const result = json('novel-score'),
    paired = json('novel-paired')
  const hash = (path) => createHash('sha256').update(read(path)).digest('hex')
  assert.equal(hash('scripts/novel-paired.mjs'), paired.code)
  assert.equal(hash('public/data/novel-score.json'), paired.primary)
  for (const sample of ['all', 'first', 'eligible', 'withoutTen']) {
    const {
      scores,
      comparisons: { still: c },
    } = paired[sample]
    assert.equal(scores.events, result[sample].scores.events)
    assert.deepEqual(scores.novel, result[sample].scores.coupled)
    assert.equal(scores.novel.hits - scores.still.hits, c.gained - c.lost)
    if (sample === 'eligible') continue
    const flips = paired.flips.filter((f) => sample === 'all' || (sample === 'first' ? f.first : !f.ten))
    for (const side of ['gained', 'lost'])
      assert.equal(flips.filter((f) => f.change === side).length, c[side])
  }
  for (const e of [...paired.flips, ...paired.original]) {
    assert.equal(e.rank <= result.selected, e.change === 'gained')
    assert.equal(e.otherRank <= result.selected, e.change === 'lost')
    assert.equal(e.logRatio > e.logCut, e.change === 'gained')
  }
})
test('globe first-event switches reproduce the issued ranks in both directions offline', async (t) => {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'self')
  t.after(() => {
    if (original) Object.defineProperty(globalThis, 'self', original)
    else delete globalThis.self
  })
  let result
  globalThis.self = {
    postMessage(x) {
      result = x
    },
  }
  await import('../src/learning.worker.ts')
  function send(data) {
    result = undefined
    self.onmessage({ data })
    assert.notEqual(result?.type, 'error', result?.message)
    return result
  }
  const cells = new Cells(240)
  const raw = read('public/data/frontier.bin')
  const base = Float64Array.from({ length: cells.n }, (_, i) => raw.readFloatLE(4 * (3 * cells.n + i)))
  const catalog = reports(read('data/catalog.csv').toString()).map(({ time, id, lat, lon, mag }) => ({
    time: Math.round(time * day),
    id,
    lat,
    lon,
    mag,
  }))
  send({ type: 'start', catalog })
  for (const training of ['novel-score', 'novel-paired']) {
    const model = json('novel-model')
    if (training === 'novel-paired') model.rules.novel = model.coupled
    send({
      type: 'novel',
      base,
      fit: json('discovery-volume'),
      model,
      small: bytes('novel-small'),
      prior: bytes('novel-prior'),
    })
    const events = json(training).flips.filter((f) => f.first)
    const times = new Set([firstIssue, end - day, ...events.map((e) => Date.parse(e.issue))])
    for (const time of [...times].reverse()) {
      const a = send({ type: 'map', id: 1, time, arm: 'novel' })
      const b = send({ type: 'map', id: 2, time, arm: 'still' })
      assert.equal(
        a.selected.reduce((x, y) => x + y, 0),
        3667,
      )
      if (time === end - day || time === firstIssue) {
        const reranked = send({ type: 'map', id: 3, time, arm: 'novel', eligible: true })
        const blocked = new Set(
          catalog
            .filter(
              (e) =>
                e.time >= Date.UTC(new Date(time).getUTCFullYear(), new Date(time).getUTCMonth()) &&
                e.time < time,
            )
            .map((e) => cells.index(e.lat, e.lon)),
        )
        assert.equal(reranked.novel.excluded, blocked.size)
        assert.equal(
          reranked.selected.reduce((x, y) => x + y, 0),
          3667,
        )
        for (const i of blocked) assert.equal(reranked.selected[i], 0)
        const ids = (s) => s.events.filter((e) => e.first).map((e) => e.id)
        assert.deepEqual(ids(a), ids(reranked))
        assert(reranked.events.every((e) => Number.isFinite(e.shapeLog)))
        assert.deepEqual(send({ type: 'map', id: 4, time, arm: 'novel' }).selected, a.selected)
      }
      assert(a.novel.since <= time && time - a.novel.since < 14 * day)
      assert(a.novel.peak > 0 && b.novel.peak === 0)
      for (const e of events.filter((row) => Date.parse(row.issue) === time)) {
        const u = a.events.find((x) => x.id === e.id),
          v = b.events.find((x) => x.id === e.id)
        assert(u.first && v.first)
        assert.equal(u.rank, e.rank)
        assert.equal(v.rank, e.otherRank)
        assert.equal(v.otherRank, e.rank)
        assert.equal(u.otherRank, e.otherRank)
        assert(Math.abs(u.shapeLog - e.logRatio) < 1e-12)
      }
    }
  }
})
