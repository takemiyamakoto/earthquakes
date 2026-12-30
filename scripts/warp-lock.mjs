// A new lock. Recheck all previous experiments without changing them.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { hash } from './clean-lock.mjs'
import { verify as earlier, json } from './gate-lock.mjs'
import { validate } from '../src/warp-maps.ts'
export { json }
export const root = 'public/data/warp-'
export function store(name, content, check) {
  const bytes = Buffer.from(content)
  if (check) assert.deepEqual(readFileSync(root + name), bytes, name)
  else writeFileSync(root + name, bytes, { flag: 'wx' })
}
const files = [
  'public/data/gate-lock.json',
  'public/data/gate-score.json',
  ...[
    'warp-fit',
    'warp-prefix',
    'warp-prior',
    'warp-design',
    'warp-moments',
    'train-warp',
    'warp-validate',
    'score-warp',
    'warp-lock',
  ].map((x) => 'scripts/' + x + '.mjs'),
  ...['warp-field', 'warp-maps', 'warp-replay'].map((x) => 'src/' + x + '.ts'),
  root + 'model.json',
  root + 'prior.bin',
]
function manifest() {
  earlier()
  const { validation, model } = json(root + 'model.json')
  validate(model)
  const chosen = validation.candidates[validation.pick]
  assert.equal(model.through, 2023)
  assert.equal(model.n, 9857)
  assert(model.weights.slice(8).some((v) => v !== 0))
  for (const k of ['tail', 'emphasis']) assert.equal(model[k], chosen[k])
  assert.equal('scale' in model, 'scale' in chosen)
  return {
    training: [2004, 2023],
    motion: [2016, 2023],
    development: [2016, 2021],
    validation: [2022, 2023],
    replay: [2024, 2025],
    target:
      'First M4.8+ report per UTC month per cell, excluding exactly 10 km after selecting firsts. Midnight issues exclude already occupied cells. No replay depths in the map.',
    baseline:
      'Start from the exact movement-off map of the previous gated study, keeping all reporting, depth and activity weights fixed. No new level terms.',
    selection:
      'Rank by strict validation win on hits and log against previous controls and historical-only movement, then win against previous controls, then mean log plus five times hit fraction. Development includes block calibration introduced after examining 2022-23.',
    verdict:
      'Strictly higher hits at 3667 of 73336 cells and mean natural log probability than every matched earlier method, movement off, historical movement and disabling the two forecast-error directions. Repeatedly inspected 2024-25 replay is exploratory.',
    hashes: Object.fromEntries(files.map((f) => [f, hash(f)])),
  }
}
export function verify() {
  assert.deepEqual(json(root + 'lock.json'), manifest())
}
async function freeze(check) {
  const { choice } = await import('./warp-validate.mjs')
  const { rules } = await import('./train-warp.mjs')
  const { errors } = await import('./warp-prior.mjs')
  const validation = choice()
  const model = rules('models')[validation.pick]
  store('model.json', JSON.stringify({ model, validation }, null, 2) + '\n', check)
  store('prior.bin', errors(2024).buffer, check)
  store('lock.json', JSON.stringify(manifest(), null, 2) + '\n', check)
  verify()
  console.log('Policy', validation.pick, 'lock', hash(root + 'lock.json'))
}
if (import.meta.main) {
  if (process.argv[2] === 'freeze') await freeze(process.argv.includes('--check'))
  else verify()
}
