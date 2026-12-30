// Freeze the complete decision rule before opening the replay catalog.
// The Boundary score is a comparison reference only. No fit reads it.
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import { isDeepStrictEqual } from 'node:util'

const root = fileURLToPath(new URL('../', import.meta.url))
const workspace = join(process.env.REPLICATION_WORKSPACE || root, sep)
const study = 'research/replication/'
const results = study + 'results/'
const previous = 'research/boundary/results/'
const freezePath = join(root, results, 'freeze.json')
const read = name => readFileSync(join(root, name))
const json = name => JSON.parse(read(name))
const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const digest = value => typeof value === 'string' && /^[0-9a-f]{64}$/.test(value)
const cells = 73336
const width = cells * 4

function files(dir, base = root) {
  return readdirSync(join(base, dir), { recursive: true, withFileTypes: true })
    .filter(entry => entry.isFile() || entry.isSymbolicLink())
    .map(entry => join(entry.parentPath, entry.name).slice(base.length).split(sep).join('/')).sort()
}

// SHA-256 of the path and content digests of the pinned Cargo manifests
// and source trees. Also works in an unpacked archive without Git metadata.
function checkMakoto() {
  const dir = '.deps/makoto/'
  const names = ['Cargo.toml']
  for (const crate of ['base', 'core', 'interp', 'learn', 'syntax', 'validate']) {
    const path = 'crates/makoto-' + crate + '/'
    names.push(path + 'Cargo.toml', ...files(dir + path + 'src', workspace).map(name => name.slice(dir.length)))
    if (existsSync(join(workspace, dir, path, 'build.rs'))) names.push(path + 'build.rs')
  }
  const input = names.sort().map(name => name + '\0' + sha(readFileSync(join(workspace, dir + name))) + '\n').join('')
  if (sha(input) !== '9e0cc3a5f29af18dc6ee99200d4f2ee6dafbbde8761798913d55af693822eeb6')
    throw new Error('Local Makoto sources differ from the revision in scripts/setup-makoto.sh')
}

function references(catalogSha256) {
  const lock = json(previous + 'freeze.json')
  if (!digest(catalogSha256) || lock.catalogSha256 !== catalogSha256)
    throw new Error('Acquisition digest differs from Boundary')
  const expected = {
    [previous + 'freeze.json']: '3db3fb32caca879704d5a2200bcbaeb5ea519b3f894ac34a3e26eab664d7ea6a',
    [previous + 'model.json']: lock.modelSha256,
    [previous + 'maps.bin']: lock.mapsSha256,
    [previous + 'score.json']: '148fa68bd60c785c002291556d4e6e83cb466686573d25a19453d1109b4e9565',
    'research/boundary/design.json': lock.designSha256,
  }
  const shared = [
    'scripts/setup-makoto.sh', 'scripts/verify-robust.mjs',
    'research/robust/design.json', 'research/robust/results/model.json',
    'research/conditional/results/model.json', 'research/patches/Cargo.toml',
    ...files('research/patches/src').filter(name => name.endsWith('.rs')),
    'research/partition/src/quadrics.rs', 'research/partition/src/sensitivity.rs',
  ]
  const imports = read(study + 'src/main.rs').toString().matchAll(/#\[path\s*=\s*"\.\.\/\.\.\/([^"]+\.rs)"\]/g)
  for (const [, name] of imports) shared.push('research/' + name)
  for (const name of shared) expected[name] = lock.sourceSha256[name]
  for (const [name, hash] of Object.entries(expected)) {
    if (!digest(hash) || sha(read(name)) !== hash)
      throw new Error('Unmatched frozen reference ' + name)
  }
  return expected
}

function validate(model, maps) {
  const labels = (prefix, n, digits) => Array.from({ length: n }, (_, i) => prefix + String(i + 1).padStart(digits, '0'))
  const order = ['real', ...labels('shuffle', 999, 3), ...labels('tight', 999, 3),
    'quadrant', ...labels('rotation', 19, 2)]
  const { arms, folds } = model
  if (model.issue !== 2024 || model.trainingThrough !== 2023 || model.cells !== cells ||
      model.firstSeed !== 800001 || model.shuffles !== 999 || model.rotations !== 19 ||
      !isDeepStrictEqual(model.steps, [0, 0.5, 1]) || !isDeepStrictEqual(arms.map(a => a.name), order))
    throw new Error('Unexpected replication model or incomplete control set')
  if (folds.length !== 20 || arms[0].walk.length !== folds.length)
    throw new Error('Missing annual training windows')
  for (const [i, f] of folds.entries()) {
    const y = 2004 + i
    const walk = arms[0].walk[i]
    if (f.year !== y || f.historyThrough !== y - 1 || f.priorThrough !== y - y % 2 - 1 ||
        !digest(f.mapSha256) || !digest(f.activeSha256) || !(f.events >= f.cases && f.cases > 0) ||
        walk.year !== y || walk.role !== f.role || !['slopes', 'gate', 'selection'].includes(f.role))
      throw new Error('Invalid replication fold ' + y)
  }
  const design = json(study + 'design.json')
  const { inner, competition } = model
  if (inner.seed !== 420001 || inner.size !== 16 || inner.seed + inner.size > model.firstSeed ||
      inner.seed !== design.inner.firstSeed || inner.size !== design.inner.sizePerFamily ||
      !isDeepStrictEqual(inner.references.map(v => v.year), design.annual.gate) ||
      !inner.references.every(v => v.sha256.length === 2 && v.sha256.every(digest) && v.sha256[0] !== v.sha256[1]))
    throw new Error('Training shuffles missing, mismatched or overlapping with evaluation')
  if (competition.issue !== model.issue || competition.eligible <= competition.matched ||
      !competition.coefficients.flat().every(Number.isFinite) ||
      !folds.every(f => f.eligible > f.cases && f.cases >= f.overlapGroups && f.overlapGroups > 0 &&
        design.annual[f.role].includes(f.year)))
    throw new Error('Missing exposures or invalid earlier competition fit')
  const selections = folds.filter(f => f.role === 'selection').length
  for (const arm of arms) {
    if (!digest(arm.mapHash) || !digest(arm.fullHash) || !arm.fit?.map || !arm.fit.active || !arm.numerical?.fits)
      throw new Error('Incomplete replication fit ' + arm.name)
    for (const key of ['distance','association','gate','gate_xx','gate_xy','fit_cases','gate_cases']) {
      if (!isDeepStrictEqual(arm.fit.active[key], arms[0].fit.active[key]))
        throw new Error('Common calibration changed under ' + arm.name + ' in ' + key)
    }
    const { weight, estimates } = arm.fit.calibration
    if (!isDeepStrictEqual(arm.fit.active.angles.law, arms[0].fit.active.angles.law) ||
        weight.length !== 3 || weight.some(x => !(x >= 0 && x <= 1)) ||
        estimates.length !== 3 || estimates.some(pair => pair.length !== 2 ||
          pair.some(x => x.years > design.annual.gate.length || !Number.isFinite(x.slope))))
      throw new Error('Incomplete two-family calibration in ' + arm.name)
    if ((!arm.eligible && arm.mapStep !== 0) || (arm.released && !arm.eligible))
      throw new Error('Invalid static gate for ' + arm.name)
    for (const [step, scores, count] of [[arm.mapStep, arm.fit.map_cal, 3], [arm.activeStep, arm.fit.active_cal, 13]]) {
      if (!Number.isInteger(step) || step < 0 || step >= count || scores.length !== count ||
          scores.some(s => s.years !== selections || s.strata.length !== 2 || !s.strata.every(Number.isFinite) || !Number.isSafeInteger(s.hits) || !Number.isFinite(s.log)))
        throw new Error('Incomplete earlier calibration for ' + arm.name)
    }
  }
  const reference = read(previous + 'maps.bin')
  if (maps.length !== 4 * width || sha(maps.subarray(0, width)) !== arms[0].mapHash ||
      !maps.subarray(width).equals(reference.subarray(width)))
    throw new Error('Invalid selected map or changed shared controls')
  for (let start = 0; start < maps.length; start += width) {
    let mass = 0
    for (let offset = start; offset < start + width; offset += 4) {
      const p = maps.readFloatLE(offset)
      if (!(p > 0 && Number.isFinite(p))) throw new Error('Invalid replication probability')
      mass += p
    }
    if (Math.abs(mass - 1) > 1e-6) throw new Error('Replication map mass differs from one')
  }
}

function checkWorkspace(expected) {
  checkMakoto()
  if (workspace === root) return
  for (const [file, hash] of Object.entries(expected)) {
    if (!file.startsWith('research/') || file.endsWith('json') &&
        !['research/conditional/results/model.json', 'research/robust/results/model.json',
          previous + 'model.json', study + 'design.json'].includes(file)) continue
    if (sha(readFileSync(join(workspace, file))) !== hash)
      throw new Error('Build workspace differs in ' + file)
  }
  const training = json('research/robust/design.json').trainingFiles
  for (const [file,hash] of Object.entries(training)) {
    if (sha(readFileSync(join(workspace,'.cache/footprint',file))) !== hash)
      throw new Error('Training workspace differs in ' + file)
  }
}

async function manifest() {
  const catalogSha256 = json('data/catalog.meta.json').sha256
  const shared = references(catalogSha256)
  await import('./verify-robust.mjs')
  const sources = [
    'scripts/lock-replication.mjs', 'data/catalog.meta.json', 'research/Cargo.toml',
    study + 'Cargo.toml', study + 'Cargo.lock',
    ...files(study + 'src').filter(name => name.endsWith('.rs')),
  ]
  const sourceSha256 = { ...shared, ...Object.fromEntries(sources.map(name => [name, sha(read(name))])) }
  const designSha256 = sha(read(study + 'design.json'))
  checkWorkspace({...sourceSha256,[study+'design.json']:designSha256})
  if (args[0] === '--check') return
  const model = read(results + 'model.json')
  const maps = read(results + 'maps.bin')
  validate(JSON.parse(model), maps)
  return {
    catalogSha256,
    modelSha256: sha(model),
    mapsSha256: sha(maps),
    designSha256, sourceSha256,
  }
}

function score(hashes) {
  if (!isDeepStrictEqual(JSON.parse(readFileSync(freezePath)), hashes))
    throw new Error('Forecast, design, sources or references changed since the replication freeze')
  if (sha(read('data/catalog.csv')) !== hashes.catalogSha256)
    throw new Error('Evaluation catalog differs from the frozen acquisition digest')
  const args = ['run', '--release', '--locked', '--manifest-path', study + 'Cargo.toml', '--']
  const result = spawnSync('cargo', [...args, 'score', root], { cwd: workspace, stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) throw new Error('Replication scoring failed with ' + (result.signal ?? result.status))
}

const args = process.argv.slice(2)
if (args.length > 1 || (args.length && !['--check','--freeze'].includes(args[0])))
  throw new Error('Usage: node scripts/lock-replication.mjs [--check|--freeze]')
const hashes = await manifest()
if (args[0] === '--check') {
  console.log('Verified the build workspace, pinned Makoto sources and earlier forecasts.')
} else if (args[0] === '--freeze') {
  writeFileSync(freezePath, JSON.stringify(hashes, null, 2) + '\n', { flag: 'wx' })
  console.log('Froze replication forecasts, both sets of 999 shuffles and matched controls.')
} else {
  score(hashes)
}
