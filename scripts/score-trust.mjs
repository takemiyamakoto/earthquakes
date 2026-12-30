// Evaluate the fixed trust forecast. The coefficient used for diagnostics
// is read from the third array, never inferred from either probability map.
//     node scripts/score-trust.mjs
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { days, reports } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'
import { blockIndex, scoreFootprint } from './score-footprint.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const pair = (left, right) => Buffer.concat([left, right])
const floats = (bytes) => Float32Array.from({ length: bytes.length / 4 }, (_, i) => bytes.readFloatLE(4 * i))

function references(
  { original, originalScore, previous, previousScore, direct, directScore },
  cells,
  area,
  catalogSha256,
) {
  const width = 4 * cells.n
  if (original.length !== 2 * width || previous.length !== 3 * width || direct.length !== 3 * width)
    throw new Error('Incomplete reference maps')
  const earlier = previous.subarray(0, width)
  const history = previous.subarray(width, 2 * width)
  const earlierControl = previous.subarray(2 * width)
  const trained = direct.subarray(0, width)
  const control = direct.subarray(width, 2 * width)
  if (
    sha(previous) !== previousScore.mapsSha256 ||
    sha(direct) !== directScore.mapsSha256 ||
    !history.equals(original.subarray(width))
  )
    throw new Error('Published reference maps changed')

  // The same history bytes and the same events must underlie every contrast.
  for (const [score, bytes] of [
    [originalScore, original],
    [previousScore.againstHistory, pair(earlier, history)],
    [previousScore.againstOriginal, pair(earlier, original.subarray(0, width))],
    [previousScore.againstConstantDepth, pair(earlier, earlierControl)],
    [previousScore.constantAgainstHistory, pair(earlierControl, history)],
    [directScore.againstHistory, pair(trained, history)],
    [directScore.againstConstantDepth, pair(trained, control)],
    [directScore.againstPreviousDepth, pair(trained, earlierControl)],
    [directScore.againstPrevious, pair(trained, earlier)],
    [directScore.againstInitial, pair(trained, direct.subarray(2 * width))],
  ]) {
    if (
      score?.mapSha256 !== sha(bytes) ||
      score.bands !== cells.rings.length ||
      score.cells !== cells.n ||
      score.area !== area ||
      score.selected !== Math.ceil(cells.n * area)
    )
      throw new Error('Published comparison or selection changed')
    if (score.catalogSha256 !== catalogSha256) throw new Error('Unmatched evaluation catalog')
  }
  return {
    againstHistory: history,
    againstDirect: trained,
    againstDirectDepth: control,
    againstPreviousDepth: earlierControl,
    againstPrevious: earlier,
  }
}

function ranked(bytes, selected) {
  const p = floats(bytes)
  if (!p.every((v) => v > 0 && Number.isFinite(v)) || Math.abs(p.reduce((s, v) => s + v, 0) - 1) > 1e-6)
    throw new Error('Expected a positive normalized probability map')
  const order = Array.from(p.keys()).sort((a, b) => p[b] - p[a] || a - b)
  const mask = new Uint8Array(p.length)
  for (let i = 0; i < selected; i++) mask[order[i]] = 1
  return { p, mask }
}

const core = ['againstHistory', 'againstDirect', 'againstConstantDepth']
const region = [...core, 'againstDirectDepth', 'againstPreviousDepth']

function diagnostics(cells, selected, forecast, others, trust, catalog) {
  const left = ranked(forecast, selected)
  const right = Object.fromEntries(region.map((key) => [key, ranked(others[key], selected)]))
  const start = days('2024-01-01'),
    end = days('2026-01-01')
  const july = days('2025-07-01'),
    october = days('2025-10-01')
  // The three blocks identified in docs/direct.md are fixed here. Use
  // actual epicenters for blocks, and forecast cells for map lookups.
  const blocks = [
    [50, 155],
    [50, 160],
    [45, 155],
  ].map(([south, west]) => ({
    south,
    west,
    id: blockIndex(south, west, 18),
  }))
  const rows = reports(catalog.toString())
    .filter((e) => e.time >= start && e.time < end && e.mag >= 4.8)
    .map((e) => ({
      cell: cells.index(e.lat, e.lon),
      block: e.time >= july && e.time < october ? blockIndex(e.lat, e.lon, 18) : -1,
    }))
  function summary(list, keys) {
    const events = list.length
    const meanTrust = events ? list.reduce((s, e) => s + trust[e.cell], 0) / events : null
    const hits = list.reduce((s, e) => s + left.mask[e.cell], 0)
    const result = { events, meanTrust, hits }
    for (const key of keys) {
      const { p, mask } = right[key]
      let historyHits = 0,
        geometryOnly = 0,
        historyOnly = 0,
        nats = 0
      for (const { cell } of list) {
        historyHits += mask[cell]
        if (left.mask[cell] && !mask[cell]) geometryOnly++
        if (!left.mask[cell] && mask[cell]) historyOnly++
        nats += Math.log(left.p[cell] / p[cell])
      }
      result[key] = {
        historyHits,
        geometryOnly,
        historyOnly,
        difference: hits - historyHits,
        nats,
        gain: events ? nats / events : null,
      }
    }
    return result
  }

  const index = (v) => Math.min(4, Math.floor(5 * v))
  const counts = [0, 0, 0, 0, 0]
  for (const v of trust) counts[index(v)]++
  const inside = (row) => blocks.some(({ id }) => id === row.block)
  return {
    about:
      'Descriptive comparisons on fixed maps. Bands include their lower endpoint and the last includes 1. Mean trust is event-weighted. Differences count trust hits minus comparison hits. The three blocks were identified after the Direct 3D replay.',
    bands: counts.map((count, i) => ({
      low: i / 5,
      high: (i + 1) / 5,
      cells: count,
      ...summary(
        rows.filter((r) => index(trust[r.cell]) === i),
        core,
      ),
    })),
    kamchatka: {
      year: 2025,
      quarter: 3,
      ...summary(rows.filter(inside), region),
      blocks: blocks.map(({ south, west, id }) => ({
        south,
        west,
        ...summary(
          rows.filter((r) => r.block === id),
          region,
        ),
      })),
    },
    remaining: summary(
      rows.filter((r) => !inside(r)),
      region,
    ),
  }
}

export function scoreTrust(input) {
  const { model, maps, catalog } = input
  const settings = JSON.parse(model)
  const { bands, area, issue, through, minimum, trainingFrom, trainingThrough, validationThrough } = settings
  if (
    bands !== 240 ||
    area !== 0.05 ||
    issue !== 2024 ||
    through !== 2025 ||
    minimum !== 4.8 ||
    trainingFrom !== 2002 ||
    trainingThrough !== 2015 ||
    validationThrough !== 2023
  )
    throw new Error('Unexpected trust forecast grid, time split or target')
  const cells = new Cells(bands)
  const width = 4 * cells.n
  if (maps.length !== 3 * width) throw new Error('Incomplete trust maps')
  const forecast = maps.subarray(0, width)
  const control = maps.subarray(width, 2 * width)
  const coefficients = maps.subarray(2 * width)
  const trust = floats(coefficients)
  if (!trust.every((v) => v >= 0 && v <= 1)) throw new Error('Invalid trust coefficient')
  const catalogSha256 = sha(catalog)
  const others = { ...references(input, cells, area, catalogSha256), againstConstantDepth: control }
  const detail = diagnostics(cells, Math.ceil(area * cells.n), forecast, others, trust, catalog)
  const result = {
    mapsSha256: sha(maps),
    modelSha256: sha(model),
    catalogSha256,
    trustSha256: sha(coefficients),
  }
  for (const [key, bytes] of Object.entries(others)) {
    const score = scoreFootprint(settings, pair(forecast, bytes), catalog, true)
    result[key] = score
    if (key === 'againstPrevious') continue
    const { kamchatka, remaining } = detail
    if (
      kamchatka.events + remaining.events !== score.events ||
      kamchatka.hits + remaining.hits !== score.hits ||
      kamchatka[key].historyHits + remaining[key].historyHits !== score.historyHits ||
      Math.abs((kamchatka[key].nats + remaining[key].nats) / score.events - score.gain) > 1e-10
    )
      throw new Error('Diagnostics disagree with the paired score')
  }
  return { ...result, diagnostics: detail }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const at = (name) => new URL('../public/data/' + name, import.meta.url)
  const read = (name) => readFileSync(at(name))
  const result = scoreTrust({
    model: read('trust-model.json'),
    maps: read('trust.bin'),
    direct: read('direct.bin'),
    directScore: JSON.parse(read('direct-score.json')),
    previous: read('discovery.bin'),
    previousScore: JSON.parse(read('discovery-score.json')),
    original: read('footprint.bin'),
    originalScore: JSON.parse(read('footprint-score.json')),
    catalog: readFileSync(new URL('../data/catalog.csv', import.meta.url)),
  })
  result.factorsSha256 = sha(read('trust-factors.bin'))
  writeFileSync(at('trust-score.json'), JSON.stringify(result, null, 2) + '\n')
}
