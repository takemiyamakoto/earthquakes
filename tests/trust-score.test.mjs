// In-memory synthetic forecasts only. Importing the scorer reads no files.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'
import { scoreTrust } from '../scripts/score-trust.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const json = (v) => Buffer.from(JSON.stringify(v) + '\n')
const close = (a, b) => assert.ok(Math.abs(a - b) < 1e-12, `${a} differs from ${b}`)
const model = {
  bands: 240,
  area: 0.05,
  issue: 2024,
  through: 2025,
  minimum: 4.8,
  trainingFrom: 2002,
  trainingThrough: 2015,
  validationThrough: 2023,
}
const cells = new Cells(model.bands)
const sites = [
  [50, 155],
  [52, 160],
  [45, 155],
  [49, 161],
  [-8, 112],
]
const indices = sites.map(([lat, lon]) => cells.index(lat, lon))
const [a, b, c, d, e] = indices

// Exactly two cells are elevated by a factor of two on each map. The
// remaining top cells are filled by index, far from the five test sites.
function map(first, second) {
  const bytes = Buffer.alloc(4 * cells.n)
  for (let i = 0; i < cells.n; i++) bytes.writeFloatLE((i === first || i === second ? 2 : 1) / (cells.n + 2), 4 * i)
  return bytes
}

function fixture() {
  const trained = map(a, c),
    control = map(b, d),
    history = map(c, d)
  const earlier = map(a, e),
    earlierControl = map(b, c),
    first = map(d, e)
  const direct = map(a, b),
    directControl = map(a, d),
    initial = map(c, e)
  const coefficients = Buffer.alloc(4 * cells.n)
  indices.forEach((cell, i) => coefficients.writeFloatLE([0, 0.2, 0.4, 0.6, 1][i], 4 * cell))
  // Two events at site a are outside the specified quarter. Site d lies in
  // the fourth, excluded, quadrant of the bounding box.
  const entries = sites.flatMap(([lat, lon], i) =>
    Array.from({ length: 16 >> i }, (_, j) => {
      const date = i === 0 && j === 0 ? '2024-07-01' : i === 0 && j === 1 ? '2025-10-01' : '2025-07-01'
      return `x${i}-${j},${date}T00:00:00.000Z,${lat},${lon},${j ? 10 : 50},4.8,"Town, Land"`
    }),
  )
  const catalog = Buffer.from(
    [
      'id,time,latitude,longitude,depth,mag,place',
      ...entries,
      'old,2023-12-31T00:00:00.000Z,50,155,15,6,Place',
      'small,2025-07-15T00:00:00.000Z,50,155,20,4.7,Place',
    ].join('\n') + '\n',
  )
  const record = (left, right) => ({
    mapSha256: sha(Buffer.concat([left, right])),
    catalogSha256: sha(catalog),
    bands: model.bands,
    area: model.area,
    cells: cells.n,
    selected: Math.ceil(cells.n * model.area),
  })
  const oldMaps = Buffer.concat([earlier, history, earlierControl])
  const directMaps = Buffer.concat([direct, directControl, initial])
  const input = {
    model: json(model),
    maps: Buffer.concat([trained, control, coefficients]),
    catalog,
    original: Buffer.concat([first, history]),
    originalScore: record(first, history),
    previous: oldMaps,
    previousScore: {
      mapsSha256: sha(oldMaps),
      againstHistory: record(earlier, history),
      againstOriginal: record(earlier, first),
      againstConstantDepth: record(earlier, earlierControl),
      constantAgainstHistory: record(earlierControl, history),
    },
    direct: directMaps,
    directScore: {
      mapsSha256: sha(directMaps),
      againstHistory: record(direct, history),
      againstConstantDepth: record(direct, directControl),
      againstPreviousDepth: record(direct, earlierControl),
      againstPrevious: record(direct, earlier),
      againstInitial: record(direct, initial),
    },
  }
  return { input, trained, coefficients, control, history, direct, directControl, earlier, earlierControl }
}

test('six paired scores and diagnostic subsets use the same events, masks and exported coefficients', () => {
  const { input, trained, coefficients, control, history, direct, directControl, earlier, earlierControl } = fixture()
  const result = scoreTrust(input)
  assert.equal(result.mapsSha256, sha(input.maps))
  assert.equal(result.modelSha256, sha(input.model))
  assert.equal(result.trustSha256, sha(coefficients))
  assert.equal(result.catalogSha256, sha(input.catalog))
  const { bands, kamchatka, remaining } = result.diagnostics
  assert.equal(
    bands.reduce((s, band) => s + band.cells, 0),
    cells.n,
  )
  assert.deepEqual(
    bands.map((band) => band.events),
    [16, 8, 4, 2, 1],
  )
  assert.deepEqual(
    bands.map((band) => band.hits),
    [16, 0, 4, 0, 0],
  )
  assert.deepEqual(
    bands.map((band) => band.meanTrust),
    [0, 0.2, 0.4, 0.6, 1].map(Math.fround),
  )
  assert.deepEqual(
    kamchatka.blocks.map((block) => [block.south, block.west, block.events]),
    [
      [50, 155, 14],
      [50, 160, 8],
      [45, 155, 4],
    ],
  )
  assert.deepEqual([kamchatka.events, kamchatka.hits, remaining.events, remaining.hits], [26, 18, 5, 2])
  close(kamchatka.meanTrust, (8 * Math.fround(0.2) + 4 * Math.fround(0.4)) / 26)
  for (const [key, other, hits] of [
    ['againstHistory', history, 6],
    ['againstConstantDepth', control, 10],
    ['againstDirect', direct, 24],
    ['againstDirectDepth', directControl, 18],
    ['againstPreviousDepth', earlierControl, 12],
    ['againstPrevious', earlier, 17],
  ]) {
    const s = result[key]
    assert.equal(s.mapSha256, sha(Buffer.concat([trained, other])))
    assert.equal(s.catalogSha256, result.catalogSha256)
    assert.deepEqual([s.events, s.hits, s.historyHits, s.withoutTen.events], [31, 20, hits, 5])
    close(s.gain, ((20 - hits) * Math.LN2) / 31)
    assert.equal(s.bootstrap.draws, 2000)
    const [lo, hi] = s.bootstrap.hitRateInterval
    assert.ok(-1 <= lo && lo <= hi && hi <= 1)
    close(lo * Math.LN2, s.bootstrap.interval[0])
    close(hi * Math.LN2, s.bootstrap.interval[1])
    if (key === 'againstPrevious') continue
    const partitions = [
      [kamchatka, remaining],
      [...kamchatka.blocks, remaining],
    ]
    if (['againstHistory', 'againstDirect', 'againstConstantDepth'].includes(key)) partitions.push(bands)
    for (const partition of partitions) {
      const sum = (field) => partition.reduce((total, row) => total + row[key][field], 0)
      assert.equal(sum('historyHits'), hits)
      assert.equal(sum('geometryOnly'), s.geometryOnly)
      assert.equal(sum('historyOnly'), s.historyOnly)
      assert.equal(sum('difference'), 20 - hits)
      close(sum('nats'), s.gain * s.events)
      for (const row of partition) close(row[key].gain * row.events, row[key].nats)
    }
  }
})

test('an invalid split, malformed array or out-of-range coefficient stops scoring', () => {
  const { input } = fixture()
  for (const [name, value] of Object.entries(model))
    assert.throws(
      () => scoreTrust({ ...input, model: json({ ...model, [name]: value + 1 }) }),
      /grid, time split or target/,
    )
  for (const name of ['maps', 'direct', 'original', 'previous'])
    assert.throws(() => scoreTrust({ ...input, [name]: input[name].subarray(4) }), /Incomplete/)
  for (const value of [NaN, Infinity, -0.01, 1.01]) {
    const maps = Buffer.from(input.maps)
    maps.writeFloatLE(value, maps.length - 4)
    assert.throws(() => scoreTrust({ ...input, maps }), /coefficient/)
  }
  for (const offset of [0, cells.n * 4]) {
    const maps = Buffer.from(input.maps)
    maps.writeFloatLE(0, offset)
    assert.throws(() => scoreTrust({ ...input, maps }), /positive normalized/)
  }
})

test('the catalog, existing binaries and published pairs must match byte for byte', () => {
  const { input } = fixture()
  assert.throws(() => scoreTrust({ ...input, catalog: Buffer.concat([input.catalog, Buffer.from(' ')]) }), /catalog/)
  for (const name of ['original', 'previous', 'direct']) {
    const bytes = Buffer.from(input[name])
    bytes[0] ^= 1
    assert.throws(() => scoreTrust({ ...input, [name]: bytes }), /Published/)
  }
  const directScore = structuredClone(input.directScore)
  directScore.againstPreviousDepth.mapSha256 = directScore.againstConstantDepth.mapSha256
  assert.throws(() => scoreTrust({ ...input, directScore }), /Published comparison/)
  const previousScore = structuredClone(input.previousScore)
  previousScore.againstHistory.selected++
  assert.throws(() => scoreTrust({ ...input, previousScore }), /selection/)
})
