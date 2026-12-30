// Freeze the complete decision rule before opening the replay catalog.
// The Boundary score is a comparison reference only. No fit reads it.
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import { isDeepStrictEqual } from 'node:util'

const root = fileURLToPath(new URL('../', import.meta.url))
const study = 'research/reliability/'
const results = study + 'results/'
const previous = 'research/boundary/results/'
const freezePath = join(root, results, 'freeze.json')
const read = name => readFileSync(join(root, name))
const json = name => JSON.parse(read(name))
const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const digest = value => typeof value === 'string' && /^[0-9a-f]{64}$/.test(value)
const cells = 73336
const width = cells * 4

function files(dir) {
  return readdirSync(join(root, dir), { recursive: true, withFileTypes: true })
    .filter(entry => entry.isFile() || entry.isSymbolicLink())
    .map(entry => join(entry.parentPath, entry.name).slice(root.length).split(sep).join('/')).sort()
}

// SHA-256 of the path and content digests of the pinned Cargo manifests
// and source trees. Also works in an unpacked archive without Git metadata.
function checkMakoto() {
  const dir = '.deps/makoto/'
  const names = ['Cargo.toml']
  for (const crate of ['base', 'core', 'interp', 'learn', 'syntax', 'validate']) {
    const path = 'crates/makoto-' + crate + '/'
    names.push(path + 'Cargo.toml', ...files(dir + path + 'src').map(name => name.slice(dir.length)))
    if (existsSync(join(root, dir, path, 'build.rs'))) names.push(path + 'build.rs')
  }
  const input = names.sort().map(name => name + '\0' + sha(read(dir + name)) + '\n').join('')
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
    'depth', 'dip', 'oriented', 'curvature', 'crossing', ...labels('rotation', 19, 2)]
  const { arms, folds } = model
  if (model.issue !== 2024 || model.trainingThrough !== 2023 || model.cells !== cells ||
      model.firstSeed !== 800001 || model.shuffles !== 999 || model.rotations !== 19 ||
      !isDeepStrictEqual(model.steps, [0, 0.5, 1]) || !isDeepStrictEqual(arms.map(a => a.name), order))
    throw new Error('Unexpected reliability model or incomplete control set')
  if (folds.length !== 20 || arms[0].walk.length !== folds.length)
    throw new Error('Missing annual training windows')
  for (const [i, f] of folds.entries()) {
    const y = 2004 + i
    const walk = arms[0].walk[i]
    if (f.year !== y || f.historyThrough !== y - 1 || f.priorThrough !== y - y % 2 - 1 ||
        !digest(f.mapSha256) || !digest(f.activeSha256) || !(f.events >= f.cases && f.cases > 0) ||
        walk.year !== y || walk.role !== f.role || !['slopes', 'gate', 'selection'].includes(f.role))
      throw new Error('Invalid reliability fold ' + y)
  }
  const selections = folds.filter(f => f.role === 'selection').length
  for (const arm of arms) {
    if (!digest(arm.mapHash) || !digest(arm.fullHash) || !arm.fit?.map || !arm.fit.mix || !arm.fit.direction)
      throw new Error('Incomplete reliability fit ' + arm.name)
    for (const [step, scores, count] of [[arm.mapStep, arm.fit.map_cal, 3], [arm.activeStep, arm.fit.active_cal, 9]]) {
      if (!Number.isInteger(step) || step < 0 || step >= count || scores.length !== count ||
          scores.some(s => s.years !== selections || !Number.isSafeInteger(s.hits) || !Number.isFinite(s.log)))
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
      if (!(p > 0 && Number.isFinite(p))) throw new Error('Invalid reliability probability')
      mass += p
    }
    if (Math.abs(mass - 1) > 1e-6) throw new Error('Reliability map mass differs from one')
  }
}

async function manifest() {
  const catalogSha256 = json('data/catalog.meta.json').sha256
  const shared = references(catalogSha256)
  await import('./verify-robust.mjs')
  const sources = [
    'scripts/lock-reliability.mjs', 'data/catalog.meta.json', 'research/Cargo.toml',
    study + 'Cargo.toml', study + 'Cargo.lock',
    ...files(study + 'src').filter(name => name.endsWith('.rs')),
  ]
  const model = read(results + 'model.json')
  const maps = read(results + 'maps.bin')
  validate(JSON.parse(model), maps)
  return {
    catalogSha256,
    modelSha256: sha(model),
    mapsSha256: sha(maps),
    designSha256: sha(read(study + 'design.json')),
    sourceSha256: { ...shared, ...Object.fromEntries(sources.map(name => [name, sha(read(name))])) },
  }
}

function score(hashes) {
  if (!isDeepStrictEqual(JSON.parse(readFileSync(freezePath)), hashes))
    throw new Error('Forecast, design, sources or references changed since the reliability freeze')
  const binary = process.env.RELIABILITY_BIN
  if (!binary) checkMakoto()
  if (sha(read('data/catalog.csv')) !== hashes.catalogSha256)
    throw new Error('Evaluation catalog differs from the frozen acquisition digest')
  const args = binary ? [] : ['run', '--release', '--locked', '--manifest-path', study + 'Cargo.toml', '--']
  const result = spawnSync(binary || 'cargo', [...args, 'score', root], { cwd: root, stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) throw new Error('Reliability scoring failed with ' + (result.signal ?? result.status))
}

const args = process.argv.slice(2)
if (args.length > 1 || (args.length && args[0] !== '--freeze'))
  throw new Error('Usage: node scripts/lock-reliability.mjs [--freeze]')
const hashes = await manifest()
if (args[0] === '--freeze') {
  writeFileSync(freezePath, JSON.stringify(hashes, null, 2) + '\n', { flag: 'wx' })
  console.log('Froze reliability forecasts, both sets of 999 shuffles and matched controls.')
} else {
  score(hashes)
}
