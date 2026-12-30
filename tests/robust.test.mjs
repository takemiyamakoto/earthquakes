import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'

const read = (name) => readFileSync(new URL('../research/robust/' + name, import.meta.url))
const sha = (data) => createHash('sha256').update(data).digest('hex')
const rules = JSON.parse(read('design.json'))
const model = JSON.parse(read('results/model.json'))
const lock = JSON.parse(read('results/lock.json'))
const score = JSON.parse(read('results/score.json'))
const sum = (a) => a.reduce((s, v) => s + v, 0)
const mean = (a) => sum(a) / a.length

test('robust fitting chronology, matched eligibility and independent permutations', () => {
  assert.deepEqual(model.areas, rules.areas)
  assert.deepEqual(model.shuffleSeeds, rules.shuffleSeeds)
  assert.equal(model.targetsAtIssue, 0)
  assert.equal(model.firstStage.at(-1).targets, 0)
  assert.equal(model.firstStage.at(-1).issue, model.issue)
  for (const [i, w] of model.firstStage.entries()) {
    assert.equal(w.issue, 2004 + 2 * i)
    assert.equal(w.firstTrainingThrough, w.issue - 1)
    assert.equal(w.firstTrainingPairs, (w.issue - 2000) / 2)
    assert.equal(w.baseWeights.length, 16)
    if (w.issue < model.issue) assert.ok(w.targets > w.independent && w.independent > 0)
  }
  assert.equal(model.order.length, 3 + rules.shuffleSeeds.length)
  const names = model.order.filter((k) => k !== 'history')
  for (const name of names) {
    const { stats } = model.models[name]
    for (const [j, s] of stats.entries()) {
      assert.equal(s.eligible, model.models.real.stats[j].eligible)
      assert.ok(s.eligible >= s.retained && s.retained > 0 && s.patches > 0)
      if (name === 'real') assert.equal(s.changed, 0)
      else assert.ok(s.changed > 0 && s.changed <= s.eligible)
    }
  }
  assert.ok(model.models.history.stats.every((v) => v === null))
})

test('all robust arms choose by the same leave-one-out rule on the same earlier targets', () => {
  const schedule = [[0, 0], ...rules.updates.flatMap((step) => rules.strengths.map((s) => [step, s]))]
  for (const { trials, selected, weights } of Object.values(model.models)) {
    assert.equal(weights.length, 16)
    assert.deepEqual(trials.map((t) => [t.steps, t.strength]), schedule)
    assert.equal(trials[selected].score, Math.max(...trials.map((t) => t.score)))
    for (const t of trials) {
      const { folds } = t
      assert.deepEqual(folds.map((w) => w.issue), model.validationIssues)
      const value = (parts) =>
        (sum(parts.map((p) => p.raw)) / sum(parts.map((p) => p.events)) +
          sum(parts.map((p) => p.weighted)) / sum(parts.map((p) => p.mass))) / 2
      for (const { issue, sectors } of folds) {
        const w = model.firstStage.find((a) => a.issue === issue)
        assert.equal(sum(sectors.map((p) => p.events)), w.targets)
        assert.equal(sum(sectors.map((p) => p.mass)), (w.targets + 3 * w.independent) / 4)
      }
      const all = folds.map((f) => value(f.sectors))
      const omitPeriods = all.map((_, i) => mean(all.filter((_, j) => i !== j)))
      const omitSectors = Array.from({ length: 6 }, (_, i) =>
        mean(folds.map((f) => value(f.sectors.filter((_, j) => i !== j)))),
      )
      const expected = 0.5 * (mean(all) + Math.min(...omitPeriods, ...omitSectors))
      assert.ok(Math.abs(expected - t.score) < 1e-12)
    }
  }
})

test('frozen maps, sources and independent 5% scorer match the multi-area replay', () => {
  assert.equal(sha(read('design.json')), lock.designSha256)
  assert.equal(sha(read('results/model.json')), lock.modelSha256)
  const bytes = read('results/maps.bin')
  assert.equal(sha(bytes), lock.mapsSha256)
  for (const [path, hash] of Object.entries(lock.sourceSha256)) {
    assert.equal(sha(readFileSync(new URL('../' + path, import.meta.url))), hash, path)
  }
  for (const k of Object.keys(lock)) assert.deepEqual(lock[k], score[k])
  const j = rules.areas.indexOf(rules.primary)
  for (const [key, ref] of [['againstHistory', 'history'], ['againstConstantDepth', 'fixed'], ['againstActivity', 'activity']]) {
    const main = score[key]
    const { quick } = score
    for (const [sample, recorded] of [
      [quick.pooled, main], [quick.firstPerMonth, main.firstPerMonth], [quick.withoutTen, main.withoutTen],
      [quick.years[2024], main.years[2024]], [quick.years[2025], main.years[2025]],
    ]) {
      assert.equal(sample.events, recorded.events)
      assert.equal(sample.maps.real.hits[j], recorded.hits)
      assert.equal(sample.maps[ref].hits[j], recorded.historyHits)
      assert.ok(Math.abs(sample.maps[ref].realGain - recorded.gain) < 1e-12)
    }
  }
  assert.equal(score.consistentWin, score.consistency.history.pass && score.consistency.fixed.pass)
  assert.equal(score.shuffles.count, model.shuffleSeeds.length)
})

test('the retrospective Myanmar example accounts for the net difference over 30 km', () => {
  const grid = new Cells(model.bands)
  const bytes = read('results/maps.bin')
  function ranks(name) {
    const offset = grid.n * model.order.indexOf(name)
    const p = Array.from({ length: grid.n }, (_, i) => bytes.readFloatLE(4 * (offset + i)))
    const indices = Array.from(p.keys()).sort((i, j) => p[j] - p[i] || i - j)
    const rank = new Uint32Array(grid.n)
    indices.forEach((i, j) => { rank[i] = j + 1 })
    return rank
  }
  const real = ranks('real'), fixed = ranks('fixed')
  const cutoff = Math.ceil(rules.primary * grid.n)
  const catalog = readFileSync(new URL('../data/catalog.csv', import.meta.url), 'utf8')
  assert.equal(sha(catalog), score.catalogSha256)
  const cells = new Map()
  for (const line of catalog.trimEnd().split('\n').slice(1)) {
    const [id, time, lat, lon, , mag] = line.split(',', 6)
    if (!/^202[45]-/.test(time) || Number(mag) < model.minimum) continue
    const i = grid.index(Number(lat), Number(lon))
    const change = Number(real[i] <= cutoff) - Number(fixed[i] <= cutoff)
    if (!change) continue
    if (!cells.has(i)) cells.set(i, { change, ids: [] })
    cells.get(i).ids.push(id)
  }
  assert.equal(real[49253], 3659)
  assert.equal(fixed[49253], 3668)
  assert.deepEqual(cells.get(49253), { change: 1, ids: ['us7000pncy', 'us7000pnkj', 'us7000pp91'] })
  assert.equal(sum([...cells.values()].map((g) => g.change * g.ids.length)), 2)
  assert.equal(sum([...cells.values()].map((g) => g.change)), 0)
})
