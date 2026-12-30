// All inputs, including baseline checksums, are made here in memory.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'
import { scoreDirect } from '../scripts/score-direct.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const json = (value) => Buffer.from(JSON.stringify(value) + '\n')
const model = {
  bands: 240,
  area: 0.05,
  issue: 2024,
  through: 2025,
  minimum: 4.8,
  trainingThrough: 2015,
  validationThrough: 2023,
}
const volume = { fit: { years: [1973, 2023], events: 500 }, patches: [{}] }
const cells = new Cells(model.bands)
const [a, b, c, d] = [10000, 20000, 30000, 40000]

// The two intended cells are twice as likely as any other. Every test cell
// lies above the low indices that fill out the top 5% when probabilities tie.
function pair(i, j) {
  const bytes = Buffer.alloc(4 * cells.n)
  for (let k = 0; k < cells.n; k++) bytes.writeFloatLE((k === i || k === j ? 2 : 1) / (cells.n + 2), k * 4)
  return bytes
}

function fixture() {
  const trained = pair(a, c),
    history = pair(c, d),
    control = pair(b, d),
    initial = pair(a, b)
  const earlier = pair(b, c),
    earlierControl = pair(a, d),
    old = pair(5000, 5001)
  const entries = [a, b, c, d].flatMap((cell, k) =>
    Array.from(
      { length: 8 >> k },
      (_, i) =>
        `e${cell}-${i},${2024 + (i % 2)}-04-01T00:00:00.000Z,${cells.lat[cell]},${cells.lon[cell]},${i ? 10 : 20},4.8,Place`,
    ),
  )
  const catalog = Buffer.from(['id,time,latitude,longitude,depth,mag,place', ...entries].join('\n') + '\n')
  const record = (first, second) => ({
    mapSha256: sha(Buffer.concat([first, second])),
    catalogSha256: sha(catalog),
    bands: cells.rings.length,
    cells: cells.n,
    area: model.area,
    selected: Math.ceil(cells.n * model.area),
  })
  const previous = Buffer.concat([earlier, history, earlierControl])
  const input = {
    model: json(model),
    volume: json(volume),
    maps: Buffer.concat([trained, control, initial]),
    original: Buffer.concat([old, history]),
    originalScore: record(old, history),
    previous,
    previousScore: {
      mapsSha256: sha(previous),
      againstHistory: record(earlier, history),
      againstOriginal: record(earlier, old),
      againstConstantDepth: record(earlier, earlierControl),
      constantAgainstHistory: record(earlierControl, history),
    },
    catalog,
  }
  return { input, trained, history, control, earlier, earlierControl, initial }
}

test('the direct forecast is first in all five paired comparisons', () => {
  const { input, trained, history, control, earlier, earlierControl, initial } = fixture()
  const result = scoreDirect(input)
  assert.equal(result.mapsSha256, sha(input.maps))
  assert.equal(result.modelSha256, sha(input.model))
  assert.equal(result.volumeSha256, sha(input.volume))
  // The four cells hold 8, 4, 2 and 1 events. Each contrast has a distinct
  // hit count, and the unchanged shape wins one of the comparisons.
  for (const [name, other, hits] of [
    ['againstHistory', history, 3],
    ['againstConstantDepth', control, 5],
    ['againstPreviousDepth', earlierControl, 9],
    ['againstPrevious', earlier, 6],
    ['againstInitial', initial, 12],
  ]) {
    const score = result[name]
    assert.equal(score.mapSha256, sha(Buffer.concat([trained, other])))
    assert.equal(score.catalogSha256, sha(input.catalog))
    assert.deepEqual([score.events, score.hits, score.historyHits], [15, 10, hits])
    assert.equal(score.withoutTen.events, 4)
    assert.ok(Math.abs(score.gain - ((10 - hits) * Math.LN2) / 15) < 1e-12)
    assert.equal(score.bootstrap.draws, 2000)
    const [low, high] = score.bootstrap.hitRateInterval
    assert.ok(low <= high && low >= -1 && high <= 1)
    assert.ok(Math.abs(low * Math.LN2 - score.bootstrap.interval[0]) < 1e-12)
    assert.ok(Math.abs(high * Math.LN2 - score.bootstrap.interval[1]) < 1e-12)
  }
})

test('wrong training windows, target definitions and malformed inputs fail before scoring', () => {
  const { input } = fixture()
  for (const [key, value] of Object.entries(model)) {
    assert.throws(
      () => scoreDirect({ ...input, model: json({ ...model, [key]: value + 1 }) }),
      /grid, time split or target/,
    )
  }
  for (const bad of [
    { ...volume, fit: { years: [1973, 2024], events: 500 } },
    { ...volume, patches: [] },
  ])
    assert.throws(() => scoreDirect({ ...input, volume: json(bad) }), /volume/)
  for (const name of ['original', 'previous', 'maps'])
    assert.throws(() => scoreDirect({ ...input, [name]: input[name].subarray(4) }), /Incomplete/)
  const invalid = Buffer.from(input.maps)
  invalid.writeFloatLE(NaN)
  assert.throws(() => scoreDirect({ ...input, maps: invalid }), /positive normalized/)
})

test('published map identities, selection and catalog must match the recorded comparison pairs', () => {
  const { input } = fixture()
  assert.throws(() => scoreDirect({ ...input, catalog: Buffer.concat([input.catalog, Buffer.from('\n')]) }), /catalog/)
  const original = Buffer.from(input.original),
    previous = Buffer.from(input.previous)
  original[0] ^= 1
  previous[0] ^= 1
  assert.throws(() => scoreDirect({ ...input, original }), /baseline/)
  assert.throws(() => scoreDirect({ ...input, previous }), /Discovery maps/)
  const previousScore = structuredClone(input.previousScore)
  previousScore.againstConstantDepth.mapSha256 = input.previousScore.againstHistory.mapSha256
  assert.throws(() => scoreDirect({ ...input, previousScore }), /baseline/)
  const originalScore = { ...input.originalScore, selected: input.originalScore.selected - 1 }
  assert.throws(() => scoreDirect({ ...input, originalScore }), /selection/)
})
