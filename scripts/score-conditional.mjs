// Run with --freeze before the first replay. This path needs the catalog's
// acquisition digest, but never opens the catalog or an existing score.
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { isDeepStrictEqual } from 'node:util'

const root = fileURLToPath(new URL('../', import.meta.url))
const results = 'research/conditional/results/'
const freezePath = join(root, results, 'freeze.json')
const read = (path) => readFileSync(join(root, path))
const json = (path) => JSON.parse(read(path))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const order = ['real', 'history', 'fixed', 'summary',
  ...Array.from({ length: 99 }, (_, i) => 'shuffle' + String(i + 1).padStart(2, '0')),
  'horizontal', 'base', 'ungated', 'muted']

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
  const earlierMaps = read('research/robust/results/maps.bin')
  const cells = earlierMaps.length / (4 * earlier.order.length)
  if (earlier.bands !== 240 || cells !== 73336) throw new Error('Unexpected robust reference grid')
  const expected = { order, cells, issue: 2024, trainingThrough: 2023, targetsAtIssue: 0 }
  for (const [key, value] of Object.entries(expected)) {
    if (!isDeepStrictEqual(settings[key], value)) throw new Error('Unexpected conditional model ' + key)
  }
  for (const task of ['static', 'active']) {
    const models = settings[task]
    if (models.length !== order.length ||
        new Set(models.slice(4, 103).map(m => m.fingerprint)).size !== 99 ||
        models.some((m, i) => m.fingerprint !== settings.static[i].fingerprint ||
          !/^[0-9a-f]{64}$/.test(m.fingerprint)))
      throw new Error('Missing or duplicated conditional fields in ' + task)
  }
  if (maps.length !== 4 * cells * order.length) throw new Error('Incomplete conditional maps')
  for (const [j, name] of order.entries()) {
    let total = 0
    for (let i = 0; i < cells; i++) {
      const p = maps.readFloatLE(4 * (j * cells + i))
      if (!(Number.isFinite(p) && p > 0)) throw new Error('Invalid probability in ' + name)
      total += p
    }
    if (Math.abs(total - 1) > 1e-6) throw new Error('Unnormalized map for ' + name)
  }
  const files = [
    'research/conditional/Cargo.toml',
    'research/conditional/Cargo.lock',
    ...rust('research/conditional/src'),
    'scripts/score-conditional.mjs',
    'scripts/verify-robust.mjs',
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
  if (!/^[0-9a-f]{64}$/.test(catalogSha256)) throw new Error('Invalid catalog acquisition digest')
  return {
    catalogSha256,
    modelSha256: sha(model),
    mapsSha256: sha(maps),
    designSha256: sha(read('research/conditional/design.json')),
    sourceSha256: Object.fromEntries(files.map((name) => [name, sha(read(name))])),
  }
}

function summary(name, report) {
  const { events, models } = report.pooled
  if (!Number.isSafeInteger(events) || events <= 0 || typeof report.consistentWin !== 'boolean')
    throw new Error('Invalid ' + name + ' report')
  for (const arm of order) {
    const { hits, meanLog } = models[arm]
    if (!Number.isFinite(meanLog) || !Array.isArray(hits) || hits.length !== 5 ||
        hits.some((v, i) => !Number.isSafeInteger(v) || v < 0 || v > events || (i > 0 && v < hits[i - 1])))
      throw new Error('Invalid ' + name + ' score for ' + arm)
  }
  return [name, events + ' cases', models.real.hits[2] + ' hits at 5%',
    'mean log ' + models.real.meanLog.toFixed(6), 'consistent win ' + report.consistentWin].join(', ')
}

function score(hashes) {
  if (!isDeepStrictEqual(JSON.parse(readFileSync(freezePath)), hashes))
    throw new Error('Forecast, design, sources or reference inputs changed since the freeze')
  if (sha(read('data/catalog.csv')) !== hashes.catalogSha256)
    throw new Error('Catalog no longer matches the frozen acquisition digest')
  const binary = process.env.CONDITIONAL_BIN
  const args = binary ? [] : ['run', '--release', '--locked', '--manifest-path', 'research/conditional/Cargo.toml', '--']
  const result = spawnSync(binary || 'cargo', [...args, 'score', root], { cwd: root, stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) throw new Error('Conditional scoring failed with ' + (result.signal ?? result.status))
  const report = json(results + 'score.json')
  const summaries = ['static', 'active'].map((key) => summary(key, report[key]))
  console.log(summaries.join('\n'))
}

const args = process.argv.slice(2)
if (args.length > 1 || (args.length && args[0] !== '--freeze'))
  throw new Error('Usage: node scripts/score-conditional.mjs [--freeze]')
await import('./verify-robust.mjs')
const hashes = manifest()
if (args[0] === '--freeze') {
  writeFileSync(freezePath, JSON.stringify(hashes, null, 2) + '\n', { flag: 'wx' })
  console.log('Froze ' + order.length + ' conditional maps and the scoring design.')
} else {
  score(hashes)
}
