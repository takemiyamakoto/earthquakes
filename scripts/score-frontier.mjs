// --freeze pins the training code, candidate, controls and scoring rule without
// opening the replay catalog or any older scores. Only a later call can score.
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { Cells } from '../src/outlook.ts'
import { scoreMixture } from './score-mixture.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const encode = (object) => JSON.stringify(object, null, 2) + '\n'
const data = 'public/data/'
const src = 'research/footprint/src/'
const network = 'research/footprint/network/network'
const robust = 'research/robust/results/'
const conditional = 'research/conditional/results/'
const order = ['frontier', 'fixed', 'noGeometry', 'initial']
const bands = 240
const width = 4 * new Cells(bands).n
const robustShuffles = Array.from({ length: 9 }, (_, i) => 'shuffle' + (i + 1))
const permutations = Array.from({ length: 99 }, (_, i) => 'Shuffle' + String(i + 1).padStart(2, '0'))
const conditionalShuffles = permutations.map((name) => 'conditional' + name)
const conditionalOrder = [
  'real',
  'history',
  'fixed',
  'summary',
  ...permutations.map((name) => name.toLowerCase()),
  'horizontal',
  'base',
  'ungated',
  'muted',
]

// The conditional study also has a different task that updates given an
// observed earthquake. Its binary stores just the static two-year forecasts.
// The final Trust array contains coefficients, not a probability map.
const references = {
  [data + 'mixture.bin']: ['mixture', 'mixtureFixed', 'mixtureWithout', 'uniform', 'global'],
  [data + 'density.bin']: ['density', 'densityFixed', 'activity', 'history', 'depthOnly'],
  [network + '.bin']: [
    'network',
    'networkFixed',
    'networkLocal',
    'networkActivity',
    'incremental',
    'history',
  ],
  [robust + 'maps.bin']: ['robust', 'robustHistory', 'robustFixed', ...robustShuffles],
  [data + 'trust.bin']: ['trust', 'trustFixed', null],
  [data + 'direct.bin']: ['direct', 'directFixed', 'directInitial'],
  [data + 'discovery.bin']: ['discovery', 'history', 'discoveryFixed'],
  [data + 'footprint.bin']: ['footprint', 'history'],
  [conditional + 'maps.bin']: [
    'conditional',
    'conditionalHistory',
    'conditionalFixed',
    'conditionalSummary',
    ...conditionalShuffles,
    'conditionalHorizontal',
    'conditionalBase',
    'conditionalUngated',
    'conditionalMuted',
  ],
}

const locks = {
  [data + 'mixture-lock.json']: data + 'mixture.bin',
  [data + 'density-lock.json']: data + 'density.bin',
  [network + '-lock.json']: network + '.bin',
  [robust + 'lock.json']: robust + 'maps.bin',
  [conditional + 'freeze.json']: conditional + 'maps.bin',
}

const dependencies = [
  'scripts/frontier-prepare.mjs',
  'scripts/score-mixture.mjs',
  'scripts/score-robust.mjs',
  'scripts/score-footprint.mjs',
  'src/outlook.ts',
  'src/catalog.ts',
  'src/feed.ts',
]

function manifest(read, root, model, bytes, details) {
  const files = [
    'frontier.rs',
    ...readdirSync(join(root, src + 'bin/frontier'), { recursive: true })
      .filter((name) => name.endsWith('.rs'))
      .sort()
      .map((name) => 'frontier/' + name.replaceAll('\\', '/')),
  ]
  const digest = (paths, prefix = '') =>
    Object.fromEntries(paths.map((path) => [path, sha(read(prefix + path))]))
  const priorSha256 = digest([...Object.keys(locks), ...Object.keys(references), conditional + 'model.json'])
  const dependencySha256 = digest(dependencies)
  const catalogSha256 = JSON.parse(read('data/catalog.meta.json')).sha256
  if (!/^[0-9a-f]{64}$/.test(catalogSha256)) throw new Error('Missing catalog acquisition digest')
  for (const [path, map] of Object.entries(locks)) {
    const lock = JSON.parse(read(path))
    if (priorSha256[map] !== lock.mapsSha256) throw new Error('Changed reference forecast ' + map)
    if (path === conditional + 'freeze.json') {
      if (
        lock.catalogSha256 !== catalogSha256 ||
        lock.modelSha256 !== priorSha256[conditional + 'model.json'] ||
        !isDeepStrictEqual(JSON.parse(read(conditional + 'model.json')).order, conditionalOrder)
      )
        throw new Error('Changed conditional forecast definition')
    }
    if (
      path === data + 'mixture-lock.json' ||
      path === data + 'density-lock.json' ||
      path === network + '-lock.json'
    ) {
      const prefix = path.startsWith(network) ? src : src + 'bin/'
      if (!isDeepStrictEqual(lock.sourceSha256, digest(Object.keys(lock.sourceSha256), prefix)))
        throw new Error('Changed training dependencies for ' + path)
    }
    if (
      path === data + 'mixture-lock.json' &&
      lock.scorerSha256 !== dependencySha256['scripts/score-mixture.mjs']
    )
      throw new Error('Changed paired scoring rule')
  }
  return {
    scorerSha256: sha(readFileSync(fileURLToPath(import.meta.url))),
    modelSha256: sha(model),
    mapsSha256: sha(bytes),
    detailsSha256: sha(details),
    sourceSha256: digest(files, src + 'bin/'),
    dependencySha256,
    priorSha256,
    catalogSha256,
  }
}

function unpack(maps, bytes, names) {
  if (bytes.length !== width * names.length) throw new Error('Incomplete probability maps')
  for (const [j, name] of names.entries()) {
    if (!name) continue
    const map = bytes.subarray(j * width, (j + 1) * width)
    let sum = 0
    for (let i = 0; i < width; i += 4) {
      const p = map.readFloatLE(i)
      if (!(p > 0 && Number.isFinite(p))) throw new Error('Invalid probability in ' + name)
      sum += p
    }
    if (Math.abs(sum - 1) > 1e-6) throw new Error('Unnormalized map for ' + name)
    if (maps[name] && !maps[name].equals(map)) throw new Error('Inconsistent copies of ' + name)
    maps[name] = map
  }
}

// Reuse the published paired masks, block draws and sensitivity definitions.
// scoreMixture names its left-hand map "mixture", so give the *old* mixture a
// temporary key inside that call. Keep its published name in the report.
export function scoreFrontier({ frontier, mixture, ...others }, catalog) {
  const controls = mixture ? { ...others, previousMixture: mixture } : others
  const report = scoreMixture({ mixture: frontier, ...controls }, catalog)
  const scores = report.comparisons
  if (mixture) {
    scores.mixture = scores.previousMixture
    delete scores.previousMixture
    report.failed = report.failed.map((n) => (n === 'previousMixture' ? 'mixture' : n))
  }
  const all = Object.keys(scores)
  const regular = all.filter((k) => !robustShuffles.includes(k) && !conditionalShuffles.includes(k))
  const groups = {
    regular,
    baselines: regular.filter((k) => !order.includes(k)),
    ablations: regular.filter((k) => order.includes(k)),
    robustShuffles: all.filter((k) => robustShuffles.includes(k)),
    conditionalShuffles: all.filter((k) => conditionalShuffles.includes(k)),
    all,
  }
  const comparisons = {}
  for (const [key, names] of Object.entries(groups)) {
    if (!names.length) continue
    const hits = Math.max(...names.map((k) => scores[k].historyHits))
    const logScore = Math.max(...names.map((k) => scores[k].historyLogScore))
    const count = (predicate) => names.filter((k) => predicate(scores[k])).length
    comparisons[key] = {
      count: names.length,
      wins: count((s) => s.beatsBoth),
      hitWins: count((s) => s.hits > s.historyHits),
      logWins: count((s) => s.gain > 0),
      positiveIntervals: count((s) => s.positiveIntervals),
      mostHits: names.filter((k) => scores[k].historyHits === hits),
      bestLog: names.filter((k) => scores[k].historyLogScore === logScore),
      hits,
      logScore,
    }
  }
  return { ...report, groups: comparisons }
}

export function replayFrontier(root, freeze = false) {
  const read = (path) => readFileSync(join(root, path))
  const model = read(data + 'frontier-model.json')
  const bytes = read(data + 'frontier.bin')
  const details = read(data + 'frontier-details.bin')
  const hashes = manifest(read, root, model, bytes, details)
  const lock = data + 'frontier-lock.json'
  if (!freeze && !isDeepStrictEqual(JSON.parse(read(lock)), hashes))
    throw new Error('Frontier maps, model, code or references changed since the freeze')
  const settings = JSON.parse(model)
  const expected = {
    bands,
    area: 0.05,
    issue: 2024,
    through: 2025,
    minimum: 4.8,
    trainingThrough: 2015,
    validationThrough: 2023,
    trainingTargetsAtIssue: 0,
    order,
  }
  for (const [k, v] of Object.entries(expected)) {
    if (!isDeepStrictEqual(settings[k], v)) throw new Error('Unexpected frontier forecast ' + k)
  }
  const maps = {}
  unpack(maps, bytes, order)
  for (const [file, names] of Object.entries(references)) unpack(maps, read(file), names)
  const components = {}
  unpack(components, details, ['incremental', 'occupancy', 'intensity', 'rank'])
  if (!components.incremental.equals(maps.incremental))
    throw new Error('Frontier details and Network incremental disagree')
  if (!maps.conditionalBase.equals(maps.conditionalFixed))
    throw new Error('Conditional base no longer matches conditional fixed')
  delete maps.conditionalBase
  if (freeze) {
    writeFileSync(join(root, lock), encode(hashes), { flag: 'wx' })
    return
  }

  // The published pair digests verify the historical map labels, including
  // the earliest forecasts that predate the study-specific lock files.
  const previous = JSON.parse(read(data + 'mixture-score.json'))
  if (
    previous.catalogSha256 !== hashes.catalogSha256 ||
    previous.mapsSha256 !== hashes.priorSha256[data + 'mixture.bin']
  )
    throw new Error('Unmatched prior replay')
  const oldKeys = { mixtureFixed: 'fixed', mixtureWithout: 'noGeometry' }
  for (const [name, map] of Object.entries(maps)) {
    if (order.includes(name) || name === 'mixture' || name.startsWith('conditional')) continue
    if (previous.comparisons[oldKeys[name] ?? name]?.mapSha256 !== sha(Buffer.concat([maps.mixture, map])))
      throw new Error('Unmatched prior probability map ' + name)
  }
  const catalog = read('data/catalog.csv')
  if (sha(catalog) !== hashes.catalogSha256) throw new Error('Catalog changed since acquisition')
  const report = scoreFrontier(maps, catalog)
  const aliases = { conditionalBase: 'conditionalFixed' }
  writeFileSync(join(root, data + 'frontier-score.json'), encode({ ...hashes, aliases, ...report }))
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const args = process.argv.slice(2)
  if (args.length > 1 || (args.length && args[0] !== '--freeze'))
    throw new Error('Usage: node scripts/score-frontier.mjs [--freeze]')
  replayFrontier(fileURLToPath(new URL('../', import.meta.url)), args[0] === '--freeze')
}
