// Pin the candidate and every earlier static forecast before opening the
// observations or any reports. Only replay may read the evaluation catalog.
import { createHash } from 'node:crypto'
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { parseCatalog } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'
import { scoreFrontier } from './score-frontier.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const encode = (object) => JSON.stringify(object, null, 2) + '\n'
const data = 'public/data/'
const src = 'research/footprint/src/'
const directional = 'research/directional/results/'
const order = ['residual', 'fixed', 'noGeometry', 'muted']
const effects = ['logIntensity', 'logRank', 'geometryIntensity', 'geometryRank']
const settings = {
  bands: 240,
  area: 0.05,
  issue: 2024,
  through: 2025,
  minimum: 4.8,
  trainingThrough: 2015,
  validationThrough: 2023,
  trainingTargetsAtIssue: 0,
}
const grid = new Cells(settings.bands)
const width = 4 * grid.n
const primary = ['real', 'history', 'fixed', 'summary']
const shuffleNames = Array.from({ length: 999 }, (_, i) => 'shuffle' + String(i + 1).padStart(3, '0'))
const directionalNames = ['directional', 'directionalHistory', 'directionalFixed', 'directionalSummary']
const frontierNames = ['frontier', 'frontierFixed', 'frontierPlain', 'starting']

function check(object, expected, name) {
  for (const [key, value] of Object.entries(expected))
    if (!isDeepStrictEqual(object[key], value)) throw new Error('Unexpected ' + name + ' ' + key)
}

// The archived Frontier manifest binds the older maps, reference locks,
// rolling learners, inputs and original scoring functions.
function manifest(root, read, model, bytes, terms) {
  const parser = (name) => JSON.parse(read(name))
  const previous = parser(data + 'frontier-lock.json')
  const extra = parser(directional + 'freeze.json')
  const catalogSha256 = parser('data/catalog.meta.json').sha256
  if (
    !/^[0-9a-f]{64}$/.test(catalogSha256) ||
    previous.catalogSha256 !== catalogSha256 ||
    extra.catalogSha256 !== catalogSha256
  )
    throw new Error('Unmatched catalog digests')
  const files = [
    'residual.rs',
    ...readdirSync(join(root, src + 'bin/residual'), { recursive: true })
      .filter((name) => name.endsWith('.rs'))
      .sort()
      .map((name) => 'residual/' + name.replaceAll('\\', '/')),
  ]
  const digest = (names, prefix = '') =>
    Object.fromEntries(names.map((name) => [name, sha(read(prefix + name))]))
  const priorSha256 = digest([
    ...Object.keys(previous.priorSha256),
    data + 'frontier-lock.json',
    data + 'frontier-model.json',
    data + 'frontier.bin',
    directional + 'freeze.json',
    directional + 'model.json',
    directional + 'maps.bin',
  ])
  check(
    priorSha256,
    {
      ...previous.priorSha256,
      [data + 'frontier.bin']: previous.mapsSha256,
      [data + 'frontier-model.json']: previous.modelSha256,
      [directional + 'model.json']: extra.modelSha256,
      [directional + 'maps.bin']: extra.mapsSha256,
    },
    'prior forecast',
  )
  const source = {}
  for (const [name, prefix] of [
    [data + 'frontier-lock.json', src + 'bin/'],
    [data + 'mixture-lock.json', src + 'bin/'],
    [data + 'density-lock.json', src + 'bin/'],
    ['research/footprint/network/network-lock.json', src],
  ]) {
    for (const [path, hash] of Object.entries(parser(name).sourceSha256)) source[prefix + path] = hash
  }
  const expected = {
    ...source,
    ...previous.dependencySha256,
    [data + 'frontier-details.bin']: previous.detailsSha256,
    'scripts/score-frontier.mjs': previous.scorerSha256,
  }
  const dependencySha256 = digest([
    ...Object.keys(expected),
    'research/footprint/Cargo.toml',
    'research/footprint/Cargo.lock',
    'research/patches/Cargo.toml',
    ...['lib', 'linalg', 'patch', 'regress', 'parallel'].map(
      (name) => 'research/patches/src/' + name + '.rs',
    ),
    ...['data', 'grid', 'geo'].map((name) => 'research/atlas/src/' + name + '.rs'),
    'scripts/setup-makoto.sh',
  ])
  check(dependencySha256, expected, 'earlier dependency')
  return {
    scorerSha256: sha(readFileSync(fileURLToPath(import.meta.url))),
    catalogSha256,
    modelSha256: sha(model),
    mapsSha256: sha(bytes),
    effectsSha256: sha(terms),
    sourceSha256: digest(files, src + 'bin/'),
    dependencySha256,
    priorSha256,
  }
}

function unpack(bytes, names) {
  if (bytes.length !== width * names.length) throw new Error('Incomplete probability maps')
  return Object.fromEntries(
    names.map((name, i) => {
      const p = bytes.subarray(i * width, (i + 1) * width)
      let sum = 0
      for (let j = 0; j < width; j += 4) {
        const v = p.readFloatLE(j)
        if (!(v > 0 && Number.isFinite(v))) throw new Error('Invalid probability in ' + name)
        sum += v
      }
      if (Math.abs(sum - 1) > 1e-6) throw new Error('Unnormalized map for ' + name)
      return [name, p]
    }),
  )
}

// Only stored static maps enter the paired replay. Skip duplicates of
// history, the conditional base (identical to fixed), and the Trust weights.
const references = {
  [data + 'frontier.bin']: frontierNames,
  [data + 'mixture.bin']: ['mixture', 'mixtureFixed', 'mixtureWithout', 'uniform', 'global'],
  [data + 'density.bin']: ['density', 'densityFixed', 'activity', 'history', 'depthOnly'],
  [data + 'trust.bin']: ['trust', 'trustFixed', null],
  [data + 'direct.bin']: ['direct', 'directFixed', 'directInitial'],
  [data + 'discovery.bin']: ['discovery', null, 'discoveryFixed'],
  [data + 'footprint.bin']: ['footprint', null],
  ['research/footprint/network/network.bin']: [
    'network',
    'networkFixed',
    'networkLocal',
    'networkActivity',
    'incremental',
    null,
  ],
  ['research/robust/results/maps.bin']: [
    'robust',
    'robustHistory',
    'robustFixed',
    ...Array.from({ length: 9 }, (_, i) => 'shuffle' + (i + 1)),
  ],
  ['research/conditional/results/maps.bin']: [
    'conditional',
    'conditionalHistory',
    'conditionalFixed',
    'conditionalSummary',
    ...Array.from({ length: 99 }, (_, i) => 'conditionalShuffle' + String(i + 1).padStart(2, '0')),
    'conditionalHorizontal',
    null,
    'conditionalUngated',
    'conditionalMuted',
  ],
  [directional + 'maps.bin']: directionalNames,
}
function predecessors(read, hashes) {
  const older = {}
  for (const [path, labels] of Object.entries(references)) {
    const raw = read(path)
    if (sha(raw) !== hashes.priorSha256[path] || raw.length !== width * labels.length)
      throw new Error('Unmatched prior forecast ' + path)
    for (const [i, name] of labels.entries()) if (name) older[name] = raw.subarray(i * width, (i + 1) * width)
  }
  if (new Set(Object.values(older).map(sha)).size !== 149)
    throw new Error('Incomplete or duplicated earlier maps')
  const extra = JSON.parse(read(directional + 'model.json'))
  check(
    extra,
    {
      order: [...primary, ...shuffleNames],
      issue: 2024,
      trainingThrough: 2023,
      targetsAtIssue: 0,
      cells: grid.n,
    },
    'directional forecast',
  )
  for (const [i, name] of directionalNames.entries())
    if (sha(older[name]) !== extra.arms[i].mapHash) throw new Error('Unmatched directional map ' + name)
  return older
}

function ranked(bytes) {
  const p = Float64Array.from({ length: grid.n }, (_, j) => bytes.readFloatLE(j * 4))
  const indices = Array.from(p.keys()).sort((i, j) => p[j] - p[i] || i - j)
  const rank = new Uint32Array(grid.n)
  indices.forEach((cell, i) => {
    rank[cell] = i + 1
  })
  return { rank, p }
}

// Choose examples only after scoring. Count every event in a cell, link to
// the earliest one, and use the same low-index tie break as the globe.
function examples(maps, catalog, comparisons) {
  const counts = new Map()
  for (const { time, mag, lat, lon, id } of parseCatalog(catalog.toString(), [])) {
    if (time < '2024' || time >= '2026' || mag < settings.minimum) continue
    const cell = grid.index(lat, lon)
    const r = counts.get(cell) ?? { cell, id, time, events: 0 }
    if (time < r.time) {
      r.time = time
      r.id = id
    }
    r.events++
    counts.set(cell, r)
  }
  const left = ranked(maps.residual)
  const result = {}
  for (const name of ['starting', 'frontier', 'noGeometry', 'muted']) {
    if (!maps[name]) continue
    const right = ranked(maps[name])
    const s = comparisons[name]
    const rows = Array.from(counts.values(), (r) => ({
      ...r,
      rank: left.rank[r.cell],
      historyRank: right.rank[r.cell],
      logTotal: r.events * Math.log(left.p[r.cell] / right.p[r.cell]),
    }))
    const up = rows.filter((r) => r.rank <= s.selected && r.historyRank > s.selected)
    const down = rows.filter((r) => r.rank > s.selected && r.historyRank <= s.selected)
    const total = (list) => list.reduce((n, r) => n + r.events, 0)
    if (total(up) !== s.geometryOnly || total(down) !== s.historyOnly || total(rows) !== s.events)
      throw new Error('Unmatched example counts')
    const largest = (list, metric) =>
      list.toSorted((a, b) => metric(b) - metric(a) || a.cell - b.cell)[0] ?? null
    result[name] = {
      gainedCells: up.length,
      lostCells: down.length,
      gained: largest(up, (r) => r.events),
      lost: largest(down, (r) => r.events),
      bestLog: largest(
        rows.filter((r) => r.logTotal > 0),
        (r) => r.logTotal,
      ),
      worstLog: largest(
        rows.filter((r) => r.logTotal < 0),
        (r) => -r.logTotal,
      ),
    }
  }
  return result
}

// Keep the old scorer's exact masks, bootstrap draws and control grouping.
// Its primary argument was named "frontier" and its third control "initial".
export function scoreResidual(maps, catalog) {
  const { residual, frontier, muted, ...controls } = maps
  if (frontier) controls.earlierFrontier = frontier
  if (muted) controls.initial = muted
  const report = scoreFrontier({ frontier: residual, ...controls }, catalog)
  const rename = (name) => (name === 'earlierFrontier' ? 'frontier' : name === 'initial' ? 'muted' : name)
  report.comparisons = Object.fromEntries(Object.entries(report.comparisons).map(([k, s]) => [rename(k), s]))
  report.failed = report.failed.map(rename)
  for (const group of Object.values(report.groups)) {
    group.mostHits = group.mostHits.map(rename)
    group.bestLog = group.bestLog.map(rename)
  }
  report.examples = examples(maps, catalog, report.comparisons)
  return report
}

// The directional study stores four complete maps. Its other static
// diagnostic predictions are available only as aggregate scores. Keep their
// point comparisons distinct from the paired tests and omit the active task.
function supplement(bytes, comparisons) {
  const { areas, pooled } = JSON.parse(bytes).static
  const { models, events } = pooled
  const j = areas.indexOf(settings.area)
  const left = comparisons.starting
  if (j < 0 || events !== left.events) throw new Error('Directional evaluation sample mismatch')
  const keys = [...primary, 'priorFixed', 'priorHistory']
  for (const [i, name] of [...directionalNames, 'conditionalFixed', 'conditionalHistory'].entries()) {
    const a = models[keys[i]],
      b = comparisons[name]
    if (a.hits[j] !== b.historyHits || !(Math.abs(a.meanLog - b.historyLogScore) < 1e-8))
      throw new Error('Unmatched directional score for ' + name)
  }
  function relative(name) {
    const m = models[name]
    const historyHits = m.hits[j],
      historyLogScore = m.meanLog
    if (
      !Number.isInteger(historyHits) ||
      historyHits < 0 ||
      historyHits > events ||
      !Number.isFinite(historyLogScore)
    )
      throw new Error('Invalid directional summary for ' + name)
    const gain = left.logScore - historyLogScore
    return { historyHits, historyLogScore, gain, beatsBoth: left.hits > historyHits && gain > 0 }
  }
  const variants = Object.fromEntries(['coarseOnly', 'localOnly', 'quarterStep'].map((k) => [k, relative(k)]))
  const scores = shuffleNames.map(relative)
  const hits = Math.max(...scores.map((s) => s.historyHits))
  const logScore = Math.max(...scores.map((s) => s.historyLogScore))
  if (
    hits !== pooled.shuffle.hits[j].max ||
    logScore !== pooled.shuffle.meanLog.max ||
    scores.length !== pooled.shuffle.count
  )
    throw new Error('Directional shuffle summary mismatch')
  const directionalShuffles = {
    count: scores.length,
    wins: scores.filter((s) => s.beatsBoth).length,
    hitWins: scores.filter((s) => left.hits > s.historyHits).length,
    logWins: scores.filter((s) => s.gain > 0).length,
    hits,
    logScore,
    mostHits: shuffleNames.filter((k, i) => scores[i].historyHits === hits),
    bestLog: shuffleNames.filter((k, i) => scores[i].historyLogScore === logScore),
  }
  return { scoreSha256: sha(bytes), events, area: areas[j], variants, directionalShuffles }
}

export function replayResidual(root, freeze = false) {
  const read = (path) => readFileSync(join(root, path))
  const bytes = read(data + 'residual.bin')
  const terms = read(data + 'residual-effects.bin')
  const model = read(data + 'residual-model.json')
  const hashes = manifest(root, read, model, bytes, terms)
  const lock = data + 'residual-lock.json'
  if (!freeze && !isDeepStrictEqual(JSON.parse(read(lock)), hashes))
    throw new Error('Residual forecast, references, inputs or program changed since the freeze')
  check(JSON.parse(model), { ...settings, order, effects }, 'residual forecast')
  if (terms.length !== effects.length * width) throw new Error('Incomplete residual contributions')
  for (let j = 0; j < terms.length; j += 4)
    if (!(Math.abs(terms.readFloatLE(j)) <= 4)) throw new Error('Invalid residual contribution')
  const candidate = unpack(bytes, order)
  const older = predecessors(read, hashes)
  if (freeze) {
    writeFileSync(join(root, lock), encode(hashes), { flag: 'wx' })
    return
  }
  // Verify all 144 paired references against Frontier before replay.
  const previous = JSON.parse(read(data + 'frontier-score.json'))
  check(previous, JSON.parse(read(data + 'frontier-lock.json')), 'previous report')
  const renamed = { frontierFixed: 'fixed', frontierPlain: 'noGeometry', starting: 'initial' }
  for (const [name, map] of Object.entries(older)) {
    if (name === 'frontier' || directionalNames.includes(name)) continue
    const prior = previous.comparisons[renamed[name] ?? name]
    if (prior?.mapSha256 !== sha(Buffer.concat([older.frontier, map])))
      throw new Error('Unmatched Frontier reference ' + name)
  }
  const catalog = read('data/catalog.csv')
  if (sha(catalog) !== hashes.catalogSha256) throw new Error('Catalog changed since acquisition')
  const report = scoreResidual({ ...candidate, ...older }, catalog)
  const extra = supplement(read(directional + 'score.json'), report.comparisons)
  const output = { ...hashes, ...report, supplement: extra }
  writeFileSync(join(root, data + 'residual-score.json'), encode(output))
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const args = process.argv.slice(2)
  if (args.length > 1 || (args.length && args[0] !== '--freeze'))
    throw new Error('Usage: node scripts/score-residual.mjs [--freeze]')
  replayResidual(fileURLToPath(new URL('../', import.meta.url)), args[0] === '--freeze')
}
