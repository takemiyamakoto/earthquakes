// Separate, deterministic evaluation. No candidates are trained or chosen here.
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { scoreFootprint } from './score-footprint.mjs'
import { signals } from '../src/discovery.ts'
import { Cells } from '../src/outlook.ts'

const at = (name) => new URL('../public/data/' + name, import.meta.url)
const read = (name) => readFileSync(at(name))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const model = JSON.parse(read('discovery-model.json'))
const prior = JSON.parse(read('footprint-score.json'))
const maps = read('discovery.bin')
const original = read('footprint.bin')
const width = new Cells(model.bands).n * 4
const trained = maps.subarray(0, width)
const history = maps.subarray(width, 2 * width)
const control = maps.subarray(2 * width)
if (
  model.issue !== 2024 ||
  model.validationThrough !== 2023 ||
  model.area !== prior.area ||
  model.bands !== prior.bands ||
  model.windows.at(-1).trainingTargets !== 0 ||
  sha(original) !== prior.mapSha256 ||
  maps.length !== 3 * width ||
  !history.equals(original.subarray(width))
)
  throw new Error('Unmatched baseline or training split')

const features = read('discovery-features.bin')
const floats = (bytes) => Float32Array.from({ length: width / 4 }, (_, i) => bytes.readFloatLE(4 * i))
signals(
  model,
  features.buffer.slice(features.byteOffset, features.byteOffset + features.length),
  floats(history),
  floats(trained),
)
const csv = readFileSync(new URL('../data/catalog.csv', import.meta.url))
if (sha(csv) !== prior.catalogSha256) throw new Error('Unmatched evaluation catalog')
const compare = (a, b) => scoreFootprint(model, Buffer.concat([a, b]), csv, true)
const results = {
  featuresSha256: sha(features),
  mapsSha256: sha(maps),
  modelSha256: sha(read('discovery-model.json')),
  volumeSha256: sha(read('discovery-volume.json')),
  // In each pair the second map plays the role of "history" in the scorer.
  againstHistory: compare(trained, history),
  againstOriginal: compare(trained, original.subarray(0, width)),
  againstConstantDepth: compare(trained, control),
  constantAgainstHistory: compare(control, history),
}
writeFileSync(at('discovery-score.json'), JSON.stringify(results, null, 2) + '\n')
