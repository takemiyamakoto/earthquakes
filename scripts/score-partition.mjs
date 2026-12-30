// Freeze with --freeze before replay. Only the catalog acquisition digest
// is needed until the complete forecast and source manifest match the lock.
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { isDeepStrictEqual } from 'node:util'

const root = fileURLToPath(new URL('../', import.meta.url))
const results = 'research/partition/results/'
const freezePath = join(root, results, 'freeze.json')
const read = (path) => readFileSync(join(root, path))
const json = (path) => JSON.parse(read(path))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const digest = (value) => typeof value === 'string' && /^[0-9a-f]{64}$/.test(value)
const controls = ['real', 'history', 'fixed', 'summary']
const experts = ['curvature', 'connectivity', 'scales', 'uncertainty', 'displacement', 'reliability', 'contrast']
const diagnostics = ['parentOnly', 'localOnly', 'bareHistory', 'bareFixed', 'bareSummary']
const shuffles = Array.from({ length: 999 }, (_, i) => 'shuffle' + String(i + 1).padStart(3, '0'))
const order = [...controls, ...shuffles]
const cells = 73336

function rust(dir) {
  const names = readdirSync(join(root, dir), { recursive: true }).filter((name) => name.endsWith('.rs')).sort()
  if (!names.length) throw new Error('No Rust sources in ' + dir)
  return names.map((name) => dir + '/' + name)
}

const matrix = (a, rows, cols) => Array.isArray(a) && a.length === rows &&
  a.every(row => Array.isArray(row) && row.length === cols && row.every(Number.isFinite))

function fitted(m) {
  if (![m.parent, m.local].every(h => matrix(h.weights, experts.length, 16) &&
      h.factor.length === experts.length && h.factor.every(v => Number.isFinite(v) && v >= 0 && v <= 1) &&
      Number.isInteger(h.selected) && h.selected >= 0 && h.selected <= 4)) return false
  if (m.trials.length !== 25 || !m.trials[0].eligible) return false
  const chosen = m.trials[5 * m.parent.selected + m.local.selected]
  return chosen.eligible && chosen.logGain >= 0 && chosen.weightedGain >= 0 &&
    chosen.hitChange[2] >= 0 && chosen.coverage >= 0
}

function manifest() {
  const model = read(results + 'model.json')
  const maps = read(results + 'maps.bin')
  const settings = JSON.parse(model)
  const earlier = json('research/robust/results/model.json')
  if (earlier.bands !== 240 || read('research/robust/results/maps.bin').length !== 4 * cells * earlier.order.length)
    throw new Error('Unexpected robust reference grid')
  const expected = { order, cells, experts, issue: 2024, trainingThrough: 2023, targetsAtIssue: 0 }
  for (const [key, value] of Object.entries(expected))
    if (!isDeepStrictEqual(settings[key], value)) throw new Error('Unexpected partition model ' + key)
  const design = json('research/partition/design.json')
  const issues = Array.from({ length: 11 }, (_, i) => 2004 + 2 * i)
  if (!isDeepStrictEqual(settings.folds.map(f => f.issue), issues) ||
      !isDeepStrictEqual([...design.trainIssues, design.issue], issues) ||
      !isDeepStrictEqual(design.calibrationIssues, issues.slice(-5, -1)) ||
      design.trainingThrough !== 2023 || design.through !== 2025)
    throw new Error('Unexpected partition training windows')
  const c = design.controls
  const refs = Array.from({ length: 12 }, (_, i) => c.referenceSeeds[0] + i)
  const contrast = Array.from({ length: 4 }, (_, i) => 710001 + i)
  if (!isDeepStrictEqual(refs, settings.referenceSeeds) || refs.at(-1) !== c.referenceSeeds[1] ||
      !isDeepStrictEqual(contrast, settings.contrastSeeds) || refs.at(-1) >= contrast[0] ||
      contrast.at(-1) >= settings.firstSeed || settings.firstSeed !== c.firstTestSeed ||
      c.shuffles !== shuffles.length || c.lastTestSeed !== c.firstTestSeed + c.shuffles - 1)
    throw new Error('Unexpected partition permutation design')
  if (![settings.globalBase, settings.activeBase].every(base => base.length === 3 &&
      base.every(m => matrix(m.weights, 2, 16) && matrix(m.ringWeights, 5, 4) &&
        m.factor.length === 7 && m.factor.every(Number.isFinite))))
    throw new Error('Invalid hierarchical base models')
  if (settings.mix.windows !== design.calibrationIssues.length ||
      !matrix(settings.mix.gain, 5, 3) || !matrix(settings.mix.hitChange, 5, 3) ||
      ![0, 0.01, 0.025, 0.05, 0.1].includes(settings.mixFraction))
    throw new Error('Invalid historical source mixture')
  let matches = 0
  for (const fold of settings.folds) {
    const d = fold.displacement
    if (fold.historyThrough !== fold.issue - 1 || fold.kernel.historyThrough !== fold.historyThrough ||
        d.historyThrough !== fold.historyThrough)
      throw new Error('Unexpected history cutoff at ' + fold.issue)
    if (d.subtiles !== 400 || d.population.length !== 30 || d.allocation.length !== 30 ||
        d.population.reduce((a,b) => a+b, 0) !== d.quiet ||
        d.allocation.reduce((a,b) => a+b, 0) !== d.sampled ||
        d.quiet !== fold.kernel.starts.reduce((a, b) => a + b, 0) ||
        d.sampled !== Math.min(6144, d.quiet) || fold.staticSources !== d.sampled)
      throw new Error('Invalid historical sources at ' + fold.issue)
    if (fold.issue === design.issue) {
      if (fold.events !== 0 || fold.matches !== 0 || fold.starts !== 0 || fold.small !== null ||
          fold.balancedMass !== undefined || fold.priorFraction !== settings.mixFraction)
        throw new Error('Training targets at final issue')
    } else if (!(fold.events >= fold.starts && fold.starts >= fold.matches && fold.matches > 0 &&
                 Math.abs(fold.balancedMass - fold.events) < 1e-6 &&
                 fold.small?.coverageThrough === fold.historyThrough &&
                 fold.small.activeSampled <= fold.small.activeMatches)) {
      throw new Error('Invalid partition sample at ' + fold.issue)
    }
    matches += fold.matches
  }
  const { arms } = settings
  if (!Array.isArray(arms) || arms.length !== order.length) throw new Error('Incomplete partition model')
  for (const [i, arm] of arms.entries()) {
    if (!digest(arm?.fingerprint) || !digest(arm.mapHash) || ('name' in arm && arm.name !== order[i]))
      throw new Error('Invalid partition arm for ' + order[i])
    if (i === 0 || i >= controls.length) {
      if (arm.changed.length !== issues.length || arm.law.count !== matches ||
          arm.reconstruction.patches < 32 || arm.reconstruction.held < 2 * arm.reconstruction.patches ||
          arm.contrast.length !== 2 ||
          !arm.contrast.every(p => p.folds === issues.length - 1 && matrix(p.sum, 2, 16)) ||
          ![arm.global, arm.active].every(fitted))
        throw new Error('Incomplete partition training for ' + order[i])
    }
  }
  if (settings.referenceLaws.length !== refs.length || settings.contrastLaws.length !== contrast.length ||
      [...settings.referenceLaws, ...settings.contrastLaws].some(law => law.count !== matches))
    throw new Error('Incomplete reference laws')
  if (new Set([arms[0], ...arms.slice(controls.length)].map((arm) => arm.fingerprint)).size !== shuffles.length + 1)
    throw new Error('Duplicated partition shuffle fields')

  // The Rust replay reconstructs each shuffled map and checks its mapHash.
  // Only the four unshuffled maps have stored bytes to verify here.
  const width = cells * 4
  if (maps.length !== width * controls.length) throw new Error('Unexpected partition map count')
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
    'research/partition/Cargo.toml',
    'research/partition/Cargo.lock',
    ...rust('research/partition/src'),
    'scripts/score-partition.mjs',
    'scripts/verify-robust.mjs',
    'research/transfer/src/features.rs',
    'research/transfer/src/hierarchy.rs',
    'research/transfer/src/inputs.rs',
    'research/transfer/src/kernel.rs',
    'research/transfer/src/sequences.rs',
    'research/transfer/src/small.rs',
    'research/transfer/results/model.json',
    'research/transfer/results/maps.bin',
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
    designSha256: sha(read('research/partition/design.json')),
    sourceSha256: Object.fromEntries(files.map((name) => [name, sha(read(name))])),
  }
}

function summary(name, report) {
  const { events, models, shuffle } = report.pooled
  if (!Number.isSafeInteger(events) || events <= 0 || typeof report.consistentWin !== 'boolean' ||
      !isDeepStrictEqual(report.areas, [0.02, 0.04, 0.05, 0.06, 0.1]))
    throw new Error('Invalid ' + name + ' report')
  const previous = ['prior', 'directional', 'transfer'].flatMap(p => [p + 'History', p + 'Fixed'])
  for (const arm of [...order, ...experts.map(name => 'without-' + name), ...diagnostics, ...previous]) {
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
  const binary = process.env.PARTITION_BIN
  const args = binary ? [] : ['run', '--release', '--locked', '--manifest-path', 'research/partition/Cargo.toml', '--']
  const result = spawnSync(binary || 'cargo', [...args, 'score', root], { cwd: root, stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) throw new Error('Partition scoring failed with ' + (result.signal ?? result.status))
  const report = json(results + 'score.json')
  const summaries = ['static', 'active'].map((key) => summary(key, report[key]))
  console.log(summaries.join('\n'))
}

const args = process.argv.slice(2)
if (args.length > 1 || (args.length && args[0] !== '--freeze'))
  throw new Error('Usage: node scripts/score-partition.mjs [--freeze]')
await import('./verify-robust.mjs')
const hashes = manifest()
if (args[0] === '--freeze') {
  writeFileSync(freezePath, JSON.stringify(hashes, null, 2) + '\n', { flag: 'wx' })
  console.log('Froze four stored maps, 999 shuffle map hashes and the partition scoring design.')
} else {
  score(hashes)
}
