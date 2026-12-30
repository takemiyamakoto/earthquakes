// Lock the five probability maps and their inputs to scoring before opening
// the evaluation catalog. The two steps are intentionally separate.
import { createHash } from 'node:crypto'
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { Cells } from '../src/outlook.ts'
import { scoreFootprint } from './score-footprint.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const json = (value) => JSON.stringify(value, null, 2) + '\n'
const order = ['trained', 'fixed', 'activity', 'history', 'depthOnly']
const networkOrder = ['trained', 'fixed', 'local', 'activity', 'incremental', 'history']

function sourceHashes(bin) {
  const files = ['density.rs']
  const dir = join(bin, 'density')
  if (existsSync(dir)) {
    for (const name of readdirSync(dir, { recursive: true }).sort()) {
      if (name.endsWith('.rs')) files.push('density/' + name.replaceAll('\\', '/'))
    }
  }
  return Object.fromEntries(files.map((name) => [name, sha(readFileSync(join(bin, name)))]))
}

function unpack(bytes, names, width) {
  if (bytes.length !== names.length * width) throw new Error('Incomplete probability maps')
  return Object.fromEntries(
    names.map((name, i) => {
      const map = bytes.subarray(i * width, (i + 1) * width)
      let total = 0
      for (let j = 0; j < width; j += 4) {
        const p = map.readFloatLE(j)
        if (!(p > 0 && Number.isFinite(p))) throw new Error('Invalid probability in ' + name)
        total += p
      }
      if (Math.abs(total - 1) > 1e-6) throw new Error('Unnormalized map for ' + name)
      return [name, map]
    }),
  )
}

export function replayDensity(root, freeze = false) {
  const workspace = join(root, 'research/footprint')
  const network = (file) => readFileSync(join(workspace, 'network', file))
  const out = (file) => join(root, 'public/data', file)
  const model = readFileSync(out('density-model.json'))
  const maps = readFileSync(out('density.bin'))
  const networkLock = network('network-lock.json')
  const hashes = {
    modelSha256: sha(model),
    mapsSha256: sha(maps),
    sourceSha256: sourceHashes(join(workspace, 'src/bin')),
    networkLockSha256: sha(networkLock),
  }
  const lock = out('density-lock.json')
  if (!freeze && !isDeepStrictEqual(JSON.parse(readFileSync(lock)), hashes))
    throw new Error('Density forecast, training code or network lock changed since the freeze')

  const settings = JSON.parse(model)
  const { bands, area, issue, through, minimum, trainingThrough, validationThrough, trainingTargetsAtIssue } =
    settings
  if (
    bands !== 240 ||
    area !== 0.05 ||
    issue !== 2024 ||
    through !== 2025 ||
    minimum !== 4.8 ||
    trainingThrough !== 2015 ||
    validationThrough !== 2023 ||
    trainingTargetsAtIssue !== 0 ||
    !isDeepStrictEqual(settings.order, order)
  )
    throw new Error('Unexpected density forecast grid, time split, target or map order')
  const n = new Cells(bands).n
  const width = 4 * n
  const { trained, fixed, activity, history, depthOnly } = unpack(maps, order, width)
  if (freeze) {
    writeFileSync(lock, json(hashes), { flag: 'wx' })
    return
  }

  const prior = JSON.parse(networkLock)
  const priorModel = network('network-model.json')
  const priorMaps = network('network.bin')
  const priorScore = JSON.parse(network('network-score.json'))
  if (
    sha(priorModel) !== prior.modelSha256 ||
    sha(priorMaps) !== prior.mapsSha256 ||
    !isDeepStrictEqual(JSON.parse(priorModel).order, networkOrder) ||
    !Object.keys(prior).every((key) => isDeepStrictEqual(prior[key], priorScore[key]))
  )
    throw new Error('Network reference changed')
  const reference = unpack(priorMaps, networkOrder, width)
  const original = readFileSync(out('footprint.bin'))
  const originalScore = JSON.parse(readFileSync(out('footprint-score.json')))
  if (
    !history.equals(reference.history) ||
    !history.equals(original.subarray(width)) ||
    sha(original) !== originalScore.mapSha256 ||
    originalScore.mapSha256 !== priorScore.footprintSha256 ||
    originalScore.bands !== bands ||
    originalScore.cells !== n ||
    originalScore.area !== area ||
    originalScore.selected !== Math.ceil(n * area)
  )
    throw new Error('Unmatched history map or selection')
  const catalog = readFileSync(join(root, 'data/catalog.csv'))
  const catalogSha256 = sha(catalog)
  if (catalogSha256 !== originalScore.catalogSha256 || catalogSha256 !== priorScore.catalogSha256)
    throw new Error('Unmatched evaluation catalog')

  // For each comparison the second map supplies the "history" fields.
  const compare = (a, b) => scoreFootprint(settings, Buffer.concat([a, b]), catalog, true)
  const report = {
    ...hashes,
    catalogSha256,
    footprintSha256: originalScore.mapSha256,
    networkSha256: prior.mapsSha256,
    againstHistory: compare(trained, history),
    againstConstantDepth: compare(trained, fixed),
    againstActivity: compare(trained, activity),
    againstDepthOnly: compare(trained, depthOnly),
    depthOnlyAgainstHistory: compare(depthOnly, history),
    againstNetwork: compare(trained, reference.trained),
    againstNetworkFixed: compare(trained, reference.fixed),
    againstIncremental: compare(trained, reference.incremental),
    activityAgainstHistory: compare(activity, history),
    constantAgainstHistory: compare(fixed, history),
  }
  writeFileSync(out('density-score.json'), json(report))
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const args = process.argv.slice(2)
  if (args.length > 1 || (args.length && args[0] !== '--freeze'))
    throw new Error('Usage: node scripts/score-density.mjs [--freeze]')
  replayDensity(fileURLToPath(new URL('../', import.meta.url)), args[0] === '--freeze')
}
