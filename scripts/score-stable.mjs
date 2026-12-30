// Lock predictions and their inputs before reading any scores or observations.
// Only static, two-year forecasts share this evaluation task.
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { Cells } from '../src/outlook.ts'
import { scoreResidual } from './score-residual.mjs'

const data = 'public/data/'
const src = 'research/footprint/src/bin/'
const transfer = 'research/transfer/results/'
const directional = 'research/directional/results/'
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const encode = (x) => JSON.stringify(x, null, 2) + '\n'
const order = ['stable', 'fixed', 'noGeometry', 'muted']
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
  order,
  effects,
}
const grid = new Cells(settings.bands)
const width = 4 * grid.n
const primary = ['real', 'history', 'fixed', 'summary']
const shuffled = Array.from({ length: 999 }, (_, i) => 'shuffle' + String(i + 1).padStart(3, '0'))
const names = (study) => [study, study + 'History', study + 'Fixed', study + 'Summary']
const diagnostics = ['transportMuted', 'directTermsMuted']
const residualNames = ['residual', 'residualFixed', 'residualPlain', 'residualMuted']

// Pin the published reports by digest so the freeze requires none of them.
// During replay Residual's pair digests recover all 152 labels unambiguously.
const deferredSha256 = {
  [data + 'residual-score.json']: '34858d4e5e4ca9b003f06b72ac3402133993be3f0c72b475a22c834942277a8f',
  [directional + 'score.json']: 'c91258bf5c121246d8aeecbf2f6ef8963e96b4a63914b2d7ef1856239d4bef9b',
  [transfer + 'score.json']: 'af95155eae1c68db61a27a9ef07ae97c92e2467c2e4e337f3ce514415b724c43',
}
function check(object, expected, name) {
  for (const [k, v] of Object.entries(expected))
    if (!isDeepStrictEqual(object[k], v)) throw new Error('Unexpected ' + name + ' ' + k)
}
function manifest(root, read, model, maps, terms) {
  const previous = JSON.parse(read(data + 'residual-lock.json'))
  const extra = JSON.parse(read(transfer + 'freeze.json'))
  const catalogSha256 = JSON.parse(read('data/catalog.meta.json')).sha256
  if (
    !/^[a-f0-9]{64}$/.test(catalogSha256) ||
    previous.catalogSha256 !== catalogSha256 ||
    extra.catalogSha256 !== catalogSha256
  )
    throw new Error('Unmatched catalog digests')
  const files = [
    'stable.rs',
    ...readdirSync(join(root, src + 'stable'), { recursive: true })
      .filter((name) => name.endsWith('.rs'))
      .sort()
      .map((name) => 'stable/' + name.replaceAll('\\', '/')),
  ]
  const digest = (names, prefix = '') =>
    Object.fromEntries(names.map((name) => [name, sha(read(prefix + name))]))
  const earlier = {
    ...previous.priorSha256,
    [data + 'residual-lock.json']: 'a6e28525850fad4c587e8469a95befe917bfeeb64c3dc024fd08502f5a5edf43',
    [data + 'residual.bin']: previous.mapsSha256,
    [data + 'residual-model.json']: previous.modelSha256,
    [data + 'residual-ablations.bin']: 'ac9e71623b939cc4d85277971f6f08bc232c612ac30d3a04565149cd0ee2a477',
    [transfer + 'freeze.json']: 'c1377c0b557e1a44cf6e5b2f697a17d25b1c3bad43dfac8328dcf668f29451cf',
    [transfer + 'maps.bin']: extra.mapsSha256,
    [transfer + 'model.json']: extra.modelSha256,
  }
  const priorSha256 = digest(Object.keys(earlier))
  check(priorSha256, earlier, 'prior forecast')
  const expected = {
    ...extra.sourceSha256,
    'research/transfer/design.json': extra.designSha256,
    ...previous.dependencySha256,
    ...Object.fromEntries(Object.entries(previous.sourceSha256).map(([k, v]) => [src + k, v])),
    'scripts/score-residual.mjs': previous.scorerSha256,
    [data + 'residual-effects.bin']: previous.effectsSha256,
  }
  const dependencySha256 = digest([
    ...Object.keys(expected).filter((path) => !(path in earlier)),
    'research/footprint/examples/residual_validation.rs',
  ])
  check({ ...dependencySha256, ...priorSha256 }, expected, 'earlier dependency')
  return {
    scorerSha256: sha(readFileSync(fileURLToPath(import.meta.url))),
    catalogSha256,
    modelSha256: sha(model),
    mapsSha256: sha(maps),
    effectsSha256: sha(terms),
    sourceSha256: digest(files, src),
    dependencySha256,
    priorSha256,
    deferredSha256,
  }
}

function unpack(bytes, labels) {
  if (bytes.length !== width * labels.length) throw new Error('Incomplete probability maps')
  return Object.fromEntries(
    labels.map((name, i) => {
      const p = bytes.subarray(i * width, (i + 1) * width)
      let sum = 0
      for (let j = 0; j < p.length; j += 4) {
        const v = p.readFloatLE(j)
        if (!(Number.isFinite(v) && v > 0)) throw new Error('Invalid probability in ' + name)
        sum += v
      }
      if (Math.abs(sum - 1) > 1e-6) throw new Error('Unnormalized map for ' + name)
      return [name, p]
    }),
  )
}

function references(read, hashes) {
  const prior = (path) => {
    const raw = read(path)
    if (sha(raw) !== hashes.priorSha256[path]) throw new Error('Changed prior ' + path)
    return raw
  }
  const residual = unpack(prior(data + 'residual.bin'), residualNames)
  const diagnostic = unpack(prior(data + 'residual-ablations.bin'), diagnostics)
  const other = unpack(prior(transfer + 'maps.bin'), names('transfer'))
  const model = JSON.parse(prior(transfer + 'model.json'))
  check(
    model,
    {
      order: [...primary, ...shuffled],
      cells: grid.n,
      issue: 2024,
      trainingThrough: 2023,
      targetsAtIssue: 0,
    },
    'transfer forecast',
  )
  for (const [i, key] of names('transfer').entries()) {
    if (sha(other[key]) !== model.arms[i].mapHash) throw new Error('Unmatched transfer map ' + key)
  }
  // Deduplicate history and conditional fixed. Trust's last field is a gate.
  const pairs = new Map()
  const add = (p) => pairs.set(sha(Buffer.concat([residual.residual, p])), p)
  for (const path of Object.keys(JSON.parse(prior(data + 'residual-lock.json')).priorSha256)) {
    if (!path.endsWith('.bin')) continue
    const raw = prior(path)
    const size = path === data + 'trust.bin' ? 2 * width : raw.length
    for (let off = 0; off < size; off += width) add(raw.subarray(off, off + width))
  }
  for (const key of residualNames.slice(1)) add(residual[key])
  const extra = { residual: residual.residual, ...other, ...diagnostic }
  const all = new Set([...pairs.values(), ...Object.values(extra)].map(sha))
  if (pairs.size !== 152 || all.size !== 159) throw new Error('Missing or duplicated earlier maps')
  return { pairs, extra }
}

function labelReferences({ pairs, extra }, read) {
  const old = JSON.parse(read(data + 'residual-score.json'))
  const renamed = { fixed: 'residualFixed', noGeometry: 'residualPlain', muted: 'residualMuted' }
  const controls = { ...extra }
  for (const [name, pair] of Object.entries(old.comparisons)) {
    const key = renamed[name] ?? name
    const p = pairs.get(pair.mapSha256)
    if (!p || key in controls) throw new Error('Unmatched Residual reference ' + key)
    controls[key] = p
    pairs.delete(pair.mapSha256)
  }
  if (pairs.size) throw new Error('Missing Residual reference labels')
  return controls
}

function group(entries) {
  const rows = Object.values(entries)
  const hits = Math.max(...rows.map((p) => p.historyHits))
  const logScore = Math.max(...rows.map((p) => p.historyLogScore))
  const winners = (predicate) => Object.keys(entries).filter((k) => predicate(entries[k]))
  return {
    count: rows.length,
    wins: rows.filter((p) => p.beatsBoth).length,
    hitWins: rows.filter((p) => p.hits > p.historyHits).length,
    logWins: rows.filter((p) => p.gain > 0).length,
    positiveIntervals: rows.filter((p) => p.positiveIntervals).length,
    hits,
    logScore,
    mostHits: winners((p) => p.historyHits === hits),
    bestLog: winners((p) => p.historyLogScore === logScore),
  }
}

// Use the exact archived scoring, block draws and examples. Its first two
// model arguments were named residual and frontier. Keep the old Frontier
// under a separate key and pull the two post-hoc maps out of the leaderboard.
export function scoreStable({ stable, residual, frontier, ...controls }, catalog) {
  if (residual) controls.frontier = residual
  if (frontier) controls.archivedFrontier = frontier
  const report = scoreResidual({ residual: stable, ...controls }, catalog)
  const rename = (k) => (k === 'frontier' ? 'residual' : k === 'archivedFrontier' ? 'frontier' : k)
  const renamed = (entries) => Object.fromEntries(Object.entries(entries).map(([k, v]) => [rename(k), v]))
  const { groups } = report
  const comparisons = renamed(report.comparisons)
  for (const g of Object.values(groups)) {
    g.bestLog = g.bestLog.map(rename)
    g.mostHits = g.mostHits.map(rename)
  }
  const select = (predicate) => Object.fromEntries(Object.entries(comparisons).filter(([k]) => predicate(k)))
  const regular = (k) => !diagnostics.includes(k) && !/^(conditionalShuffle|shuffle)\d+$/.test(k)
  for (const [label, filter] of Object.entries({
    regular,
    baselines: (k) => regular(k) && !order.includes(k),
    diagnostics: (k) => diagnostics.includes(k),
  })) {
    const members = select(filter)
    if (Object.keys(members).length) groups[label] = group(members)
    else delete groups[label]
  }
  return { ...report, comparisons, failed: report.failed.map(rename), examples: renamed(report.examples) }
}

// Use only static scores. These additional arms have no stored probability
// maps, so they cannot contribute paired block intervals or examples.
function supplement(raw, study, comparisons) {
  const { areas, pooled } = JSON.parse(raw).static
  const { models, events, shuffle } = pooled
  const left = comparisons.starting
  const j = areas.indexOf(settings.area)
  if (j < 0 || events !== left.events) throw new Error('Unmatched static sample for ' + study)
  const checkScores = {
    ...Object.fromEntries(primary.map((k, i) => [k, names(study)[i]])),
    priorFixed: 'conditionalFixed',
    priorHistory: 'conditionalHistory',
  }
  if (study === 'transfer')
    Object.assign(checkScores, {
      directionalFixed: 'directionalFixed',
      directionalHistory: 'directionalHistory',
    })
  for (const [k, name] of Object.entries(checkScores)) {
    const m = models[k],
      p = comparisons[name]
    if (m.hits[j] !== p.historyHits || !(Math.abs(m.meanLog - p.historyLogScore) < 1e-8))
      throw new Error('Unmatched ' + study + ' score for ' + name)
  }
  function relative(k) {
    const historyHits = models[k].hits[j],
      historyLogScore = models[k].meanLog
    if (
      !Number.isInteger(historyHits) ||
      historyHits < 0 ||
      historyHits > events ||
      !Number.isFinite(historyLogScore)
    )
      throw new Error('Invalid ' + study + ' score for ' + k)
    const gain = left.logScore - historyLogScore
    return { historyHits, historyLogScore, gain, beatsBoth: left.hits > historyHits && gain > 0 }
  }
  const variants = Object.fromEntries(['coarseOnly', 'localOnly', 'quarterStep'].map((k) => [k, relative(k)]))
  const summary = group(Object.fromEntries(shuffled.map((k) => [k, { hits: left.hits, ...relative(k) }])))
  delete summary.positiveIntervals
  if (
    summary.count !== shuffle.count ||
    summary.hits !== shuffle.hits[j].max ||
    summary.logScore !== shuffle.meanLog.max
  )
    throw new Error('Unmatched shuffle summary for ' + study)
  return study === 'directional'
    ? { scoreSha256: sha(raw), events, area: areas[j], variants, directionalShuffles: summary }
    : { transferScoreSha256: sha(raw), transferVariants: variants, transferShuffles: summary }
}

export function replayStable(root, freeze = false) {
  const read = (path) => readFileSync(join(root, path))
  const maps = read(data + 'stable.bin')
  const terms = read(data + 'stable-effects.bin')
  const model = read(data + 'stable-model.json')
  const hashes = manifest(root, read, model, maps, terms)
  const lock = join(root, data + 'stable-lock.json')
  if (!freeze && !isDeepStrictEqual(JSON.parse(readFileSync(lock)), hashes))
    throw new Error('Stable forecast, references, inputs or program changed since the freeze')
  check(JSON.parse(model), settings, 'stable forecast')
  if (terms.length !== width * effects.length) throw new Error('Incomplete stable contributions')
  for (let i = 0; i < terms.length; i += 4)
    if (!(Math.abs(terms.readFloatLE(i)) <= 4)) throw new Error('Invalid stable contribution')
  const candidate = unpack(maps, order)
  const earlier = references(read, hashes)
  if (freeze) {
    writeFileSync(lock, encode(hashes), { flag: 'wx' })
    return
  }
  const published = (path) => {
    const raw = read(path)
    if (sha(raw) !== hashes.deferredSha256[path]) throw new Error('Changed prior report ' + path)
    return raw
  }
  const controls = labelReferences(earlier, published)
  const a = published(directional + 'score.json')
  const b = published(transfer + 'score.json')
  const catalog = read('data/catalog.csv')
  if (sha(catalog) !== hashes.catalogSha256) throw new Error('Catalog changed since acquisition')
  const report = scoreStable({ ...candidate, ...controls }, catalog)
  const extra = {
    ...supplement(a, 'directional', report.comparisons),
    ...supplement(b, 'transfer', report.comparisons),
  }
  writeFileSync(join(root, data + 'stable-score.json'), encode({ ...hashes, ...report, supplement: extra }))
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const args = process.argv.slice(2)
  if (args.length > 1 || (args.length && args[0] !== '--freeze'))
    throw new Error('Usage: node scripts/score-stable.mjs [--freeze]')
  replayStable(fileURLToPath(new URL('../', import.meta.url)), args[0] === '--freeze')
}
