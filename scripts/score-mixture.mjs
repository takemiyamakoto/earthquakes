// Run with --freeze to commit the probability maps and weights without
// opening any observations. A separate invocation replays the frozen maps.
import { createHash } from 'node:crypto'
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { day, days, reports } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'
import { blockIndex } from './score-footprint.mjs'
import { evaluationRows } from './score-robust.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const json = (value) => JSON.stringify(value, null, 2) + '\n'
const order = ['mixture', 'fixed', 'noGeometry', 'uniform', 'global']
const bands = 240
const area = 0.05
const grid = new Cells(bands)
const width = 4 * grid.n
const selected = Math.ceil(area * grid.n)
// This was already a known source of repeated misses (docs/density.md).
// It is a descriptive sensitivity check only.
const amorgosCell = 58440

function sourceHashes(bin) {
  const files = ['mixture.rs']
  const dir = join(bin, 'mixture')
  if (existsSync(dir)) {
    for (const name of readdirSync(dir, { recursive: true }).sort()) {
      if (name.endsWith('.rs')) files.push('mixture/' + name.replaceAll('\\', '/'))
    }
  }
  return Object.fromEntries(files.map((name) => [name, sha(readFileSync(join(bin, name)))]))
}

function unpack(bytes, names) {
  if (bytes.length !== names.length * width) throw new Error('Incomplete probability maps')
  const result = {}
  for (const [i, name] of names.entries()) {
    if (!name) continue // The last Trust array holds weights.
    const part = bytes.subarray(i * width, (i + 1) * width)
    let total = 0
    for (let j = 0; j < width; j += 4) {
      const p = part.readFloatLE(j)
      if (!(p > 0 && Number.isFinite(p))) throw new Error('Invalid probability in ' + name)
      total += p
    }
    if (Math.abs(total - 1) > 1e-6) throw new Error('Unnormalized map for ' + name)
    result[name] = part
  }
  return result
}

function checkWeights(weights) {
  if (weights.length !== 3 * width) throw new Error('Incomplete mixture weights')
  for (let i = 0; i < weights.length; i += 12) {
    let sum = 0
    for (let j = 0; j < 12; j += 4) {
      const w = weights.readFloatLE(i + j)
      if (!(w >= 0 && w <= 1)) throw new Error('Invalid mixture weight')
      sum += w
    }
    if (Math.abs(sum - 1) > 1e-6) throw new Error('Unnormalized mixture weights')
  }
}

// Verify each complete file against its lock or published score. Repeated
// copies of the original history map must agree byte for byte.
function references(root, densityLock, catalogSha256) {
  const read = (path) => readFileSync(join(root, path))
  const parsed = (path) => JSON.parse(read(path))
  const checkCatalog = (score) => {
    if (score.catalogSha256 !== catalogSha256) throw new Error('Unmatched evaluation catalog')
  }
  function locked(prefix, lock, expected, names, file = '.bin') {
    const model = read(prefix + 'model.json')
    const bytes = read(prefix.slice(0, -1) + file)
    const score = parsed(prefix + 'score.json')
    checkCatalog(score)
    if (
      sha(bytes) !== lock.mapsSha256 ||
      sha(model) !== lock.modelSha256 ||
      !Object.keys(lock).every((key) => isDeepStrictEqual(lock[key], score[key])) ||
      !isDeepStrictEqual(JSON.parse(model).order, expected)
    )
      throw new Error('Unmatched prior forecast at ' + prefix)
    return unpack(bytes, names)
  }
  function published(name, names) {
    const prefix = 'public/data/' + name
    const bytes = read(prefix + '.bin')
    const score = parsed(prefix + '-score.json')
    checkCatalog(score.againstHistory ?? score)
    if (sha(bytes) !== (score.mapsSha256 ?? score.mapSha256))
      throw new Error('Unmatched published map for ' + name)
    return unpack(bytes, names)
  }
  const networkPath = 'research/footprint/network/network-'
  const networkLock = read(networkPath + 'lock.json')
  if (sha(networkLock) !== densityLock.networkLockSha256) throw new Error('Network lock changed')
  const density = locked(
    'public/data/density-',
    densityLock,
    ['trained', 'fixed', 'activity', 'history', 'depthOnly'],
    ['density', 'densityFixed', 'activity', 'history', 'depthOnly'],
  )
  const network = locked(
    networkPath,
    JSON.parse(networkLock),
    ['trained', 'fixed', 'local', 'activity', 'incremental', 'history'],
    ['network', 'networkFixed', 'networkLocal', 'networkActivity', 'incremental', 'history'],
  )
  const robustPath = 'research/robust/results/'
  const robust = locked(
    robustPath,
    parsed(robustPath + 'lock.json'),
    ['real', 'history', 'fixed', ...Array.from({ length: 9 }, (_, i) => 'shuffle' + (i + 1))],
    ['robust', 'robustHistory', 'robustFixed', ...Array.from({ length: 9 }, (_, i) => 'shuffle' + (i + 1))],
    '/maps.bin',
  )
  const footprint = published('footprint', ['footprint', 'history'])
  const discovery = published('discovery', ['discovery', 'history', 'discoveryFixed'])
  const direct = published('direct', ['direct', 'directFixed', 'directInitial'])
  const trust = published('trust', ['trust', 'trustFixed', null])
  for (const source of [density, network, discovery]) {
    if (!source.history.equals(footprint.history)) throw new Error('Unmatched history map')
  }
  return {
    history: footprint.history,
    ...density,
    ...network,
    ...robust,
    ...trust,
    ...direct,
    ...discovery,
    ...footprint,
  }
}

function ranked(bytes) {
  const p = Float64Array.from({ length: grid.n }, (_, i) => bytes.readFloatLE(4 * i))
  const order = Array.from(p.keys()).sort((a, b) => p[b] - p[a] || a - b)
  const mask = new Uint8Array(p.length)
  let mass = 0
  for (let j = 0; j < selected; j++) {
    mask[order[j]] = 1
    mass += p[order[j]]
  }
  return { p, mask, mass }
}

// Use the robust study's first-per-month and 100 km / 30 day cuts. Attach
// blocks using the actual epicenters, never the cell centers.
function observations(catalog) {
  const rows = evaluationRows(catalog, grid)
  const start = days('2024-01-01'),
    end = days('2026-01-01')
  const points = reports(catalog.toString()).filter((p) => p.time >= start && p.time < end && p.mag >= 4.8)
  if (!rows.length || rows.length !== points.length) throw new Error('Unexpected evaluation sample')
  const seen = new Set()
  for (const [i, row] of rows.entries()) {
    const { lat, lon, time } = points[i]
    if (grid.index(lat, lon) !== row.cell || Math.round(time * day) !== row.time)
      throw new Error('Unmatched observation')
    row.block = blockIndex(lat, lon, 12 * (row.year - 2024) + Number(row.month.slice(5)) - 1)
    row.firstInCell = !seen.has(row.cell)
    seen.add(row.cell)
  }
  return rows
}

// Same draws, accumulation order and percentiles as scoreFootprint. Each
// sampled block updates every pair at once. Empty blocks are drawn too.
function bootstrap(rows, left, controls) {
  const draws = 2000,
    blocks = 36 * 72 * 8,
    seed = 2024
  const stride = controls.length * 2
  const totals = new Float64Array(blocks * stride)
  const counts = new Uint32Array(blocks)
  for (const { block, cell } of rows) {
    counts[block]++
    for (const [i, right] of controls.entries()) {
      const j = block * stride + 2 * i
      totals[j] += Math.log(left.p[cell] / right.p[cell])
      totals[j + 1] += left.mask[cell] - right.mask[cell]
    }
  }
  const samples = Array.from({ length: stride }, () => new Float64Array(draws))
  const sums = new Float64Array(stride)
  let state = seed
  for (let d = 0; d < draws;) {
    sums.fill(0)
    let n = 0
    for (let i = 0; i < blocks; i++) {
      state = (state * 16807) % 2147483647
      const b = Math.floor((state / 2147483647) * blocks)
      if (!counts[b]) continue
      n += counts[b]
      const offset = b * stride
      for (let j = 0; j < stride; j++) sums[j] += totals[offset + j]
    }
    if (!n) continue
    for (let j = 0; j < stride; j++) samples[j][d] = sums[j] / n
    d++
  }
  function interval(values) {
    values.sort()
    return [0.025, 0.975].map((q) => values[Math.round(q * (draws - 1))])
  }
  return controls.map((_, i) => ({
    draws,
    seed,
    blocks,
    degrees: 5,
    months: 3,
    interval: interval(samples[2 * i]),
    hitRateInterval: interval(samples[2 * i + 1]),
  }))
}

function summary(rows, left, right) {
  const events = rows.length
  const used = new Set(),
    historyUsed = new Set()
  let hits = 0,
    historyHits = 0,
    geometryOnly = 0,
    historyOnly = 0,
    gain = 0,
    logScore = 0,
    historyLogScore = 0
  for (const { cell } of rows) {
    const a = left.mask[cell],
      b = right.mask[cell]
    if (a) used.add(cell)
    if (b) historyUsed.add(cell)
    hits += a
    historyHits += b
    if (a && !b) geometryOnly++
    if (b && !a) historyOnly++
    gain += Math.log(left.p[cell] / right.p[cell])
    logScore += Math.log(left.p[cell])
    historyLogScore += Math.log(right.p[cell])
  }
  return {
    events,
    hits,
    misses: events - hits,
    empty: selected - used.size,
    historyHits,
    historyEmpty: selected - historyUsed.size,
    geometryOnly,
    historyOnly,
    gain: events ? gain / events : null,
    logScore: events ? logScore / events : null,
    historyLogScore: events ? historyLogScore / events : null,
  }
}

export function scoreMixture({ mixture, ...maps }, catalog) {
  const rows = observations(catalog)
  const left = ranked(mixture)
  const names = Object.keys(maps)
  const controls = names.map((key) => ranked(maps[key]))
  const intervals = bootstrap(rows, left, controls)
  const catalogSha256 = sha(catalog)
  const comparisons = {}
  for (const [i, key] of names.entries()) {
    const right = controls[i]
    const full = summary(rows, left, right)
    const sample = (predicate) => summary(rows.filter(predicate), left, right)
    const bootstrap = intervals[i]
    comparisons[key] = {
      bands,
      area,
      cells: grid.n,
      selected,
      mass: left.mass,
      historyMass: right.mass,
      ...full,
      years: { 2024: sample((r) => r.year === 2024), 2025: sample((r) => r.year === 2025) },
      firstPerMonth: sample((r) => r.first),
      withoutTen: sample((r) => r.depth !== 10),
      independent: sample((r) => r.independent),
      uniqueCells: sample((r) => r.firstInCell),
      amorgos: sample((r) => r.cell === amorgosCell),
      withoutAmorgos: sample((r) => r.cell !== amorgosCell),
      bootstrap,
      catalogSha256,
      mapSha256: sha(Buffer.concat([mixture, maps[key]])),
      beatsBoth: full.hits > full.historyHits && full.gain > 0,
      positiveIntervals: bootstrap.hitRateInterval[0] > 0 && bootstrap.interval[0] > 0,
    }
  }
  const failed = names.filter((key) => !comparisons[key].beatsBoth)
  return {
    catalogSha256,
    amorgosCell,
    comparisons,
    failed,
    allBeaten: failed.length === 0,
    allPositiveIntervals: names.every((key) => comparisons[key].positiveIntervals),
  }
}

export function replayMixture(root, freeze = false) {
  const out = (name) => join(root, 'public/data', name)
  const model = readFileSync(out('mixture-model.json'))
  const bytes = readFileSync(out('mixture.bin'))
  const weights = readFileSync(out('mixture-weights.bin'))
  const densityLock = readFileSync(out('density-lock.json'))
  const hashes = {
    scorerSha256: sha(readFileSync(fileURLToPath(import.meta.url))),
    modelSha256: sha(model),
    mapsSha256: sha(bytes),
    weightsSha256: sha(weights),
    sourceSha256: sourceHashes(join(root, 'research/footprint/src/bin')),
    densityLockSha256: sha(densityLock),
  }
  const lock = out('mixture-lock.json')
  if (!freeze && !isDeepStrictEqual(JSON.parse(readFileSync(lock)), hashes))
    throw new Error('Mixture model, maps, weights, code or density lock changed since the freeze')
  const settings = JSON.parse(model)
  const expected = {
    bands,
    area,
    issue: 2024,
    through: 2025,
    minimum: 4.8,
    trainingThrough: 2015,
    validationThrough: 2023,
    trainingTargetsAtIssue: 0,
    order,
  }
  for (const [key, value] of Object.entries(expected))
    if (!isDeepStrictEqual(settings[key], value)) throw new Error('Unexpected mixture forecast ' + key)
  const maps = unpack(bytes, order)
  checkWeights(weights)
  if (freeze) {
    writeFileSync(lock, json(hashes), { flag: 'wx' })
    return
  }

  const catalog = readFileSync(join(root, 'data/catalog.csv'))
  const prior = references(root, JSON.parse(densityLock), sha(catalog))
  const result = scoreMixture({ ...maps, ...prior }, catalog)
  writeFileSync(out('mixture-score.json'), json({ ...hashes, ...result }))
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const args = process.argv.slice(2)
  if (args.length > 1 || (args.length && args[0] !== '--freeze'))
    throw new Error('Usage: node scripts/score-mixture.mjs [--freeze]')
  replayMixture(fileURLToPath(new URL('../', import.meta.url)), args[0] === '--freeze')
}
