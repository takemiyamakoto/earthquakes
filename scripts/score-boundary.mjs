// Freeze with --freeze before replay. Only the catalog acquisition digest
// is needed until the complete forecast and source manifest match the lock.
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { isDeepStrictEqual } from 'node:util'

const root = fileURLToPath(new URL('../', import.meta.url))
const results = 'research/boundary/results/'
const freezePath = join(root, results, 'freeze.json')
const read = (path) => readFileSync(join(root, path))
const json = (path) => JSON.parse(read(path))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const digest = (value) => typeof value === 'string' && /^[0-9a-f]{64}$/.test(value)
const controls = ['real', 'history', 'fixed', 'summary']
const experts = ['curvature', 'connectivity', 'scales', 'uncertainty', 'displacement', 'reliability', 'contrast', 'cutoff']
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

function fitted(m, active) {
  if (![m.parent, m.local].every(h => matrix(h.weights, experts.length, 16) &&
      h.factor.length === experts.length && h.factor.every(v => Number.isFinite(v) && v >= 0 && v <= 1) &&
      Number.isInteger(h.selected) && h.selected >= 0 && h.selected <= 4)) return false
  if (m.trials.length !== 25 || !m.trials[0].eligible) return false
  const chosen = m.trials[5 * m.parent.selected + m.local.selected]
  for (const name of ['original', 'clustered', 'joint', 'bearing', 'distance']) {
    const v = m[name]
    if (!(Number.isInteger(v.index) && v.index >= 0 && v.index < 25 &&
        matrix([v.parent, v.local], 2, experts.length))) return false
    if (['original', 'clustered'].includes(name) && (v.parent[7] || v.local[7])) return false
  }
  if (m.bearing.parent.some(Boolean) || m.bearing.index >= 5 ||
      m.distance.local.some(Boolean) || m.distance.index % 5) return false
  const selected = active ? m.bearing : m.joint
  return chosen.eligible && chosen.logGain >= 0 && chosen.weightedGain >= 0 &&
    chosen.stableCoverage >= 0 && chosen.month + 1e-10 >= chosen.peakMonth &&
    chosen.block + 1e-10 >= chosen.peakBlock &&
    selected.index === 5 * m.parent.selected + m.local.selected &&
    isDeepStrictEqual(m.parent.factor, selected.parent) && isDeepStrictEqual(m.local.factor, selected.local)
}

function cutoff(f) {
  return f.folds === 10 && matrix(f.sum, 2, 16) && f.pairs.length === 2 &&
    f.pairs.every(v => Number.isSafeInteger(v) && v > 0)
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
    if (!isDeepStrictEqual(settings[key], value)) throw new Error('Unexpected boundary model ' + key)
  const design = json('research/boundary/design.json')
  const issues = Array.from({ length: 11 }, (_, i) => 2004 + 2 * i)
  if (!isDeepStrictEqual(settings.folds.map(f => f.issue), issues) ||
      !isDeepStrictEqual([...design.trainIssues, design.issue], issues) ||
      !isDeepStrictEqual(design.calibrationIssues, issues.slice(-5, -1)) ||
      design.trainingThrough !== 2023 || design.through !== 2025)
    throw new Error('Unexpected boundary training windows')
  const c = design.controls
  const refs = Array.from({ length: 12 }, (_, i) => c.referenceSeeds[0] + i)
  const contrast = Array.from({ length: 4 }, (_, i) => 710001 + i)
  if (!isDeepStrictEqual(refs, settings.referenceSeeds) || refs.at(-1) !== c.referenceSeeds[1] ||
      !isDeepStrictEqual(contrast, settings.contrastSeeds) || refs.at(-1) >= contrast[0] ||
      contrast.at(-1) >= settings.firstSeed || settings.firstSeed !== c.firstTestSeed ||
      c.shuffles !== shuffles.length || c.lastTestSeed !== c.firstTestSeed + c.shuffles - 1)
    throw new Error('Unexpected boundary permutation design')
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
      throw new Error('Invalid boundary sample at ' + fold.issue)
    }
    matches += fold.matches
  }
  if (!fitted(settings.bearingHistory, true) || !cutoff(settings.historyCutoff))
    throw new Error('Invalid horizontal bearing control')
  const prior = json('research/partition/results/model.json')
  for (const key of ['order', 'globalBase', 'activeBase', 'activeHistory', 'mix', 'referenceLaws', 'contrastLaws'])
    if (!isDeepStrictEqual(settings[key], prior[key])) throw new Error('Shared baseline changed ' + key)
  const { arms } = settings
  if (!Array.isArray(arms) || arms.length !== order.length) throw new Error('Incomplete boundary model')
  for (const [i, arm] of arms.entries()) {
    if (!digest(arm?.fingerprint) || !digest(arm.mapHash) || ('name' in arm && arm.name !== order[i]))
      throw new Error('Invalid boundary arm for ' + order[i])
    const before = prior.arms[i]
    if (before.fingerprint !== arm.fingerprint || !isDeepStrictEqual(before.changed, arm.changed) ||
        !isDeepStrictEqual(before.contrast, arm.contrast) || !isDeepStrictEqual(before.law, arm.law))
      throw new Error('Assignment changed for ' + order[i])
    if (i > 0 && i < controls.length && arm.mapHash !== before.mapHash)
      throw new Error('Baseline map changed for ' + order[i])
    if (i === 0 || i >= controls.length) {
      if (arm.stageHashes.length !== 2 || !arm.stageHashes.every(digest) ||
          arm.stageHashes[0] !== before.mapHash || arm.cutoff.length !== 2 ||
          !arm.cutoff.every(cutoff) || !isDeepStrictEqual(arm.cutoff.map(c => c.pairs),
            arms[0].cutoff.map(c => c.pairs)))
        throw new Error('Invalid stage or cutoff fit ' + order[i])
      for (const task of ['global', 'active']) {
        for (const part of ['parent', 'local']) {
          if (!isDeepStrictEqual(arm[task][part].weights.slice(0, 7), before[task][part].weights) ||
              !isDeepStrictEqual(arm[task].original[part].slice(0, 7), before[task][part].factor))
            throw new Error('Original slope or allocation mismatch for ' + order[i])
        }
      }
      if (arm.changed.length !== issues.length || arm.law.count !== matches ||
          arm.reconstruction.patches < 32 || arm.reconstruction.held < 2 * arm.reconstruction.patches ||
          arm.contrast.length !== 2 ||
          !arm.contrast.every(p => p.folds === issues.length - 1 && matrix(p.sum, 2, 16)) ||
          !fitted(arm.global, false) || !fitted(arm.active, true))
        throw new Error('Incomplete boundary training for ' + order[i])
    }
  }
  if (settings.referenceLaws.length !== refs.length || settings.contrastLaws.length !== contrast.length ||
      [...settings.referenceLaws, ...settings.contrastLaws].some(law => law.count !== matches))
    throw new Error('Incomplete reference laws')
  if (new Set([arms[0], ...arms.slice(controls.length)].map((arm) => arm.fingerprint)).size !== shuffles.length + 1)
    throw new Error('Duplicated boundary shuffle fields')

  const walk = json(results + 'stability.json')
  if (!isDeepStrictEqual(walk.map(w => w.first), [2010,2012,2014,2016]) ||
      walk.some(w => w.through !== w.first + 7 ||
        [w.static,w.active].some(t => (t.following === null) !== (w.through === 2023))))
    throw new Error('Incomplete stability check')
  for (const [task, name] of [['static','global'], ['active','active']]) {
    const last = walk.at(-1)[task]
    const m = arms[0][name]
    if (last.selected !== 5 * m.parent.selected + m.local.selected ||
        !isDeepStrictEqual(last.parent, m.parent.factor) || !isDeepStrictEqual(last.local, m.local.factor))
      throw new Error('Inconsistent final selection for ' + task)
    const { windows, ...record } = m.trials[last.selected]
    if (windows.length !== 4 || !isDeepStrictEqual(record, last.training))
      throw new Error('Inconsistent calibration trial for ' + task)
  }
  // The Rust replay reconstructs each shuffled map and checks its mapHash.
  // Only the four unshuffled maps have stored bytes to verify here.
  const width = cells * 4
  if (maps.length !== width * controls.length) throw new Error('Unexpected boundary map count')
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
    'research/boundary/Cargo.toml',
    'research/boundary/Cargo.lock',
    results + 'stability.json',
    ...rust('research/boundary/src'),
    ...rust('research/partition/src'),
    'research/partition/results/model.json',
    'research/partition/results/maps.bin',
    'research/partition/results/freeze.json',
    'scripts/score-boundary.mjs',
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
    designSha256: sha(read('research/boundary/design.json')),
    sourceSha256: Object.fromEntries(files.map((name) => [name, sha(read(name))])),
  }
}

function summary(name, report, primary = true) {
  const { events, models, shuffle } = report.pooled
  if (!Number.isSafeInteger(events) || events <= 0 || typeof report.consistentWin !== 'boolean' ||
      !isDeepStrictEqual(report.areas, [0.02, 0.04, 0.05, 0.06, 0.1]))
    throw new Error('Invalid ' + name + ' report')
  const previous = ['prior', 'directional', 'transfer'].flatMap(p => [p + 'History', p + 'Fixed'])
  const menu = [...order, ...experts.map(name => 'without-' + name), ...diagnostics, ...previous]
  for (const arm of primary ? menu : order) {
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
  const binary = process.env.BOUNDARY_BIN
  const args = binary ? [] : ['run', '--release', '--locked', '--manifest-path', 'research/boundary/Cargo.toml', '--']
  const result = spawnSync(binary || 'cargo', [...args, 'score', root], { cwd: root, stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) throw new Error('Partition scoring failed with ' + (result.signal ?? result.status))
  const report = json(results + 'score.json')
  summary('halfMap static', report.variants.halfMap.static, false)
  for (const name of ['original', 'clustered', 'joint', 'distance', 'halfBearing']) {
    const tasks = ['original', 'clustered'].includes(name) ? ['static', 'active'] : ['active']
    for (const task of tasks) summary(name + ' ' + task, report.variants[name][task], false)
  }
  for (const name of ['real', ...shuffles]) {
    for (const key of ['selected', 'half']) {
      const x = report.bearing[name][key]
      if (!(x.maxRingDifference >= 0 && x.maxRingDifference < 1e-12 &&
        x.changedCaps <= report.informativeStarts && x.replacedTiles >= x.changedCaps))
        throw new Error('Inconsistent distance control in ' + name)
    }
  }
  const summaries = ['static', 'active'].map((key) => summary(key, report[key]))
  console.log(summaries.join('\n'))
}

const args = process.argv.slice(2)
if (args.length > 1 || (args.length && args[0] !== '--freeze'))
  throw new Error('Usage: node scripts/score-boundary.mjs [--freeze]')
await import('./verify-robust.mjs')
const hashes = manifest()
if (args[0] === '--freeze') {
  writeFileSync(freezePath, JSON.stringify(hashes, null, 2) + '\n', { flag: 'wx' })
  console.log('Froze four primary maps, 999 shuffles, staged controls and the boundary design.')
} else {
  score(hashes)
}
