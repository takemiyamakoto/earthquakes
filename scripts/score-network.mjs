// Freeze the exploratory forecast before opening the evaluation catalog.
//     node scripts/score-network.mjs --freeze
//     node scripts/score-network.mjs
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { Cells } from '../src/outlook.ts'
import { scoreFootprint } from './score-footprint.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const pair = (a, b) => Buffer.concat([a, b])
const json = (value) => JSON.stringify(value, null, 2) + '\n'
const order = ['trained', 'fixed', 'local', 'activity', 'incremental', 'history']
const sources = ['network', 'connections', 'direct', 'trust', 'discovery', 'layers', 'main']

export function replayNetwork(root, freeze = false) {
  const workspace = join(root, 'research/footprint')
  const out = (file) => join(workspace, 'network', file)
  const model = readFileSync(out('network-model.json'))
  const maps = readFileSync(out('network.bin'))
  const hashes = {
    modelSha256: sha(model),
    mapsSha256: sha(maps),
    sourceSha256: Object.fromEntries(
      sources.map((name) => [name + '.rs', sha(readFileSync(join(workspace, 'src', name + '.rs')))]),
    ),
  }
  const lock = out('network-lock.json')
  if (!freeze && !isDeepStrictEqual(JSON.parse(readFileSync(lock)), hashes))
    throw new Error('Network forecast or training code changed since the freeze')

  const settings = JSON.parse(model)
  const { bands, area, issue, through, minimum, trainingThrough, validationThrough, trainingTargetsAtIssue } = settings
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
    throw new Error('Unexpected network forecast grid, time split, target or map order')
  const n = new Cells(bands).n
  const width = 4 * n
  if (maps.length !== order.length * width) throw new Error('Incomplete network maps')
  const [trained, fixed, local, activity, incremental, history] = order.map((name, i) => {
    const bytes = maps.subarray(i * width, (i + 1) * width)
    let total = 0
    for (let j = 0; j < width; j += 4) {
      const p = bytes.readFloatLE(j)
      if (!(p > 0 && Number.isFinite(p))) throw new Error('Invalid probability in ' + name)
      total += p
    }
    if (Math.abs(total - 1) > 1e-6) throw new Error('Unnormalized map for ' + name)
    return bytes
  })
  if (freeze) {
    writeFileSync(lock, json(hashes), { flag: 'wx' })
    return
  }

  const read = (file) => readFileSync(join(root, 'public/data', file))
  const original = read('footprint.bin')
  const originalScore = JSON.parse(read('footprint-score.json'))
  const trust = read('trust.bin')
  const trustScore = JSON.parse(read('trust-score.json'))
  if (original.length !== 2 * width || !history.equals(original.subarray(width)))
    throw new Error('Unmatched history map')
  if (trust.length !== 3 * width || sha(trust) !== trustScore.mapsSha256)
    throw new Error('Unmatched adaptive maps')
  const adaptive = trust.subarray(0, width)
  const adaptiveFixed = trust.subarray(width, 2 * width)
  const catalog = readFileSync(join(root, 'data/catalog.csv'))
  const catalogSha256 = sha(catalog)
  for (const [score, bytes] of [
    [originalScore, original],
    [trustScore.againstHistory, pair(adaptive, history)],
    [trustScore.againstConstantDepth, pair(adaptive, adaptiveFixed)],
  ]) {
    if (
      score?.mapSha256 !== sha(bytes) ||
      score.bands !== bands ||
      score.cells !== n ||
      score.area !== area ||
      score.selected !== Math.ceil(n * area)
    )
      throw new Error('Published reference maps or selection changed')
    if (score.catalogSha256 !== catalogSha256) throw new Error('Unmatched evaluation catalog')
  }

  // The second map supplies the "history" fields of each paired score.
  const compare = (a, b) => scoreFootprint(settings, pair(a, b), catalog, true)
  const result = {
    ...hashes,
    catalogSha256,
    footprintSha256: originalScore.mapSha256,
    trustSha256: trustScore.mapsSha256,
    againstHistory: compare(trained, history),
    againstConstantDepth: compare(trained, fixed),
    againstLocal: compare(trained, local),
    againstActivity: compare(trained, activity),
    againstTrust: compare(trained, adaptive),
    againstTrustDepth: compare(trained, adaptiveFixed),
    constantAgainstHistory: compare(fixed, history),
    activityAgainstHistory: compare(activity, history),
    incrementalAgainstHistory: compare(incremental, history),
    incrementalAgainstConstantDepth: compare(incremental, fixed),
  }
  writeFileSync(out('network-score.json'), json(result))
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const args = process.argv.slice(2)
  if (args.length > 1 || (args.length && args[0] !== '--freeze'))
    throw new Error('Usage: node scripts/score-network.mjs [--freeze]')
  replayNetwork(fileURLToPath(new URL('../', import.meta.url)), args[0] === '--freeze')
}
