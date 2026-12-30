// Freeze with --freeze before replay. Only the catalog acquisition digest
// is needed until the complete forecast and source manifest match the lock.
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { isDeepStrictEqual } from 'node:util'

const root = fileURLToPath(new URL('../', import.meta.url))
const results = 'research/transfer/results/'
const freezePath = join(root, results, 'freeze.json')
const read = (path) => readFileSync(join(root, path))
const json = (path) => JSON.parse(read(path))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const digest = (value) => typeof value === 'string' && /^[0-9a-f]{64}$/.test(value)
const controls = ['real', 'history', 'fixed', 'summary']
const shuffles = Array.from({ length: 999 }, (_, i) => 'shuffle' + String(i + 1).padStart(3, '0'))
const order = [...controls, ...shuffles]
const cells = 73336

function rust(dir) {
  const names = readdirSync(join(root, dir), { recursive: true }).filter((name) => name.endsWith('.rs')).sort()
  if (!names.length) throw new Error('No Rust sources in ' + dir)
  return names.map((name) => dir + '/' + name)
}

function manifest() {
  const model = read(results + 'model.json')
  const maps = read(results + 'maps.bin')
  const settings = JSON.parse(model)
  const earlier = json('research/robust/results/model.json')
  if (earlier.bands !== 240 || read('research/robust/results/maps.bin').length !== 4 * cells * earlier.order.length)
    throw new Error('Unexpected robust reference grid')
  const expected = { order, cells, issue: 2024, trainingThrough: 2023, targetsAtIssue: 0 }
  for (const [key, value] of Object.entries(expected))
    if (!isDeepStrictEqual(settings[key], value)) throw new Error('Unexpected transfer model ' + key)
  const design = json('research/transfer/design.json')
  const issues = [...design.trainIssues, design.issue]
  if (!isDeepStrictEqual(settings.folds.map(f => f.issue), issues))
    throw new Error('Unexpected transfer training windows')
  for (const fold of settings.folds) {
    if (fold.historyThrough !== fold.issue - 1 || fold.kernel.historyThrough !== fold.historyThrough)
      throw new Error('Unexpected history cutoff at ' + fold.issue)
    if (fold.issue === design.issue) {
      if (fold.small !== null || fold.events || fold.matches || fold.starts)
        throw new Error('Training targets at final issue')
    } else if (!fold.small || fold.small.coverageThrough !== fold.issue - 1 ||
               fold.small.activeSampled > fold.small.activeMatches) {
      throw new Error('Invalid transfer sample at ' + fold.issue)
    }
  }
  const { arms } = settings
  if (!Array.isArray(arms) || arms.length !== order.length) throw new Error('Incomplete transfer model')
  for (const [i, arm] of arms.entries()) {
    if (!digest(arm?.fingerprint) || !digest(arm.mapHash) || ('name' in arm && arm.name !== order[i]))
      throw new Error('Invalid transfer arm for ' + order[i])
  }
  if (new Set([arms[0], ...arms.slice(controls.length)].map((arm) => arm.fingerprint)).size !== shuffles.length + 1)
    throw new Error('Duplicated transfer shuffle fields')

  // The Rust replay reconstructs each shuffled map and checks its mapHash.
  // Only the four unshuffled maps have stored bytes to verify here.
  const width = cells * 4
  if (maps.length !== width * controls.length) throw new Error('Unexpected transfer map count')
  for (const [i, name] of controls.entries()) {
    const bytes = maps.subarray(i * width, (i + 1) * width)
    if (sha(bytes) !== arms[i].mapHash) throw new Error('Unmatched static map for ' + name)
    let total = 0
    for (let j = 0; j < width; j += 4) {
      const p = bytes.readFloatLE(j)
      if (!(Number.isFinite(p) && p > 0)) throw new Error('Invalid probability in ' + name)
      total += p
    }
    if (Math.abs(total - 1) > 1e-6) throw new Error('Unnormalized map for ' + name)
  }
  const files = [
    'research/transfer/Cargo.toml',
    'research/transfer/Cargo.lock',
    ...rust('research/transfer/src'),
    'scripts/score-transfer.mjs',
    'scripts/verify-robust.mjs',
    'research/directional/src/report.rs',
    'research/directional/results/model.json',
    'research/directional/results/maps.bin',
    'research/conditional/src/learner.rs',
    'research/conditional/src/shape.rs',
    'research/conditional/results/model.json',
    'research/conditional/results/maps.bin',
    'research/robust/design.json',
    'research/robust/src/activity.rs',
    'research/robust/results/model.json',
    'research/robust/results/maps.bin',
    'research/footprint/network/network.bin',
    'research/footprint/network/network-model.json',
    'research/atlas/src/data.rs',
    'research/atlas/src/geo.rs',
    'research/atlas/src/grid.rs',
    'research/patches/Cargo.toml',
    ...rust('research/patches/src'),
    'scripts/setup-makoto.sh',
  ]
  const catalogSha256 = json('data/catalog.meta.json').sha256
  if (!digest(catalogSha256)) throw new Error('Invalid catalog acquisition digest')
  return {
    catalogSha256,
    modelSha256: sha(model),
    mapsSha256: sha(maps),
    designSha256: sha(read('research/transfer/design.json')),
    sourceSha256: Object.fromEntries(files.map((name) => [name, sha(read(name))])),
  }
}

function summary(name, report) {
  const { events, models, shuffle } = report.pooled
  if (!Number.isSafeInteger(events) || events <= 0 || typeof report.consistentWin !== 'boolean' ||
      !isDeepStrictEqual(report.areas, [0.02, 0.04, 0.05, 0.06, 0.1]))
    throw new Error('Invalid ' + name + ' report')
  for (const arm of order) {
    const { hits, meanLog } = models[arm] ?? {}
    if (!Number.isFinite(meanLog) || !Array.isArray(hits) || hits.length !== 5 ||
        hits.some((v, i) => !Number.isSafeInteger(v) || v < 0 || v > events || (i > 0 && v < hits[i - 1])))
      throw new Error('Invalid ' + name + ' score for ' + arm)
  }
  const { real } = models
  const hit = (arm) => real.hits[2] > models[arm].hits[2]
  const log = (arm) => real.meanLog > models[arm].meanLog
  const hits = shuffles.filter(hit).length
  const logs = shuffles.filter(log).length
  const both = shuffles.filter((arm) => hit(arm) && log(arm)).length
  const all = both === shuffles.length
  if (shuffle.count !== shuffles.length || shuffle.hits[2].beaten !== hits || shuffle.meanLog.beaten !== logs ||
      shuffle.beatenBoth !== both || shuffle.all999 !== all || report.all999 !== all ||
      report.shufflePass !== (hits >= 950 && logs >= 950))
    throw new Error('Inconsistent ' + name + ' shuffle comparison')
  return [name, events + ' cases', real.hits[2] + ' hits at 5%', 'mean log ' + real.meanLog.toFixed(6),
    'beat ' + hits + '/999 shuffles on hits, ' + logs + '/999 on log score and ' + both + '/999 on both',
    'consistent win ' + report.consistentWin].join(', ')
}

function score(hashes) {
  if (!isDeepStrictEqual(JSON.parse(readFileSync(freezePath)), hashes))
    throw new Error('Forecast, design, sources or reference inputs changed since the freeze')
  if (sha(read('data/catalog.csv')) !== hashes.catalogSha256)
    throw new Error('Catalog no longer matches the frozen acquisition digest')
  const binary = process.env.TRANSFER_BIN
  const args = binary ? [] : ['run', '--release', '--locked', '--manifest-path', 'research/transfer/Cargo.toml', '--']
  const result = spawnSync(binary || 'cargo', [...args, 'score', root], { cwd: root, stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) throw new Error('Transfer scoring failed with ' + (result.signal ?? result.status))
  const report = json(results + 'score.json')
  const summaries = ['static', 'active'].map((key) => summary(key, report[key]))
  console.log(summaries.join('\n'))
}

const args = process.argv.slice(2)
if (args.length > 1 || (args.length && args[0] !== '--freeze'))
  throw new Error('Usage: node scripts/score-transfer.mjs [--freeze]')
await import('./verify-robust.mjs')
const hashes = manifest()
if (args[0] === '--freeze') {
  writeFileSync(freezePath, JSON.stringify(hashes, null, 2) + '\n', { flag: 'wx' })
  console.log('Froze four stored maps, 999 shuffle map hashes and the transfer scoring design.')
} else {
  score(hashes)
}
