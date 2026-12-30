// Independent retrospective benchmark. Verify the recursive chain of
// earlier models without overwriting any published experiment.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { hash } from './clean-lock.mjs'
import { verify as earlier, json } from './support-lock.mjs'
import { validatePolicy } from '../src/gate-policy.ts'
export { json }
export const root = 'public/data/gate-'
export function store(name, content, check) {
  const bytes = Buffer.from(content)
  if (check) assert.deepEqual(readFileSync(root + name), bytes, name)
  else writeFileSync(root + name, bytes, { flag: 'wx' })
}
const files = [
  'public/data/support-lock.json',
  'public/data/support-score.json',
  'data/footprint-history.meta.json',
  ...['gate-fit', 'gate-data', 'gate-quality', 'gate-lock', 'train-gate', 'gate-validate', 'score-gate'].map(
    (x) => 'scripts/' + x + '.mjs',
  ),
  ...['gate-field', 'gate-features', 'gate-policy', 'gate-maps', 'gate-replay'].map(
    (x) => 'src/' + x + '.ts',
  ),
  root + 'model.json',
  root + 'quality.bin',
]
function manifest() {
  earlier()
  const { validation, model } = json(root + 'model.json')
  validatePolicy(model)
  assert.equal(model.count, 9857)
  assert.equal(model.through, 2023)
  assert.equal(model.tilt, validation.candidates[validation.pick].tilt)
  assert.equal(Boolean(model.interior), Boolean(validation.candidates[validation.pick].interior))
  assert.equal(model.boundary, validation.candidates[validation.pick].boundary)
  assert(model.gate.slice(6).some((x) => x > 0))
  return {
    training: [2004, 2023],
    gateTraining: [2016, 2023],
    development: [2016, 2021],
    validation: [2022, 2023],
    replay: [2024, 2025],
    target:
      'First M4.8+ event per cell per UTC month, then exclude depths of exactly 10 km. Earlier occupied cells excluded before normalization and ranking. No replay depths in the forecast.',
    selection:
      'Compare likelihood, cutoff-weighted and blended rules plus two boundary variants developed on validation. Prefer a strict validation win against the previous support variants and all four matched controls, then maximize mean log plus five times hit fraction. Refit through 2023. Also test the selected receiver with all patch weights set to one.',
    verdict:
      'Strictly exceed every matched comparison on both hits in the top 3667 of 73336 cells and mean natural log probability. The previously inspected replay is exploratory.',
    hashes: Object.fromEntries(files.map((p) => [p, hash(p)])),
  }
}
export function verify() {
  assert.deepEqual(json(root + 'lock.json'), manifest())
}
async function freeze(check) {
  const { decision, rules } = await import('./gate-validate.mjs')
  const { folder } = await import('./gate-data.mjs')
  const validation = decision()
  const model = rules('models')[validation.pick]
  store('model.json', JSON.stringify({ model, validation }, null, 2) + '\n', check)
  store('quality.bin', readFileSync(folder + 'quality-2024.bin'), check)
  store('lock.json', JSON.stringify(manifest(), null, 2) + '\n', check)
  verify()
  console.log('Policy', validation.pick, 'lock', hash(root + 'lock.json'))
}
if (import.meta.main) {
  if (process.argv[2] === 'freeze') await freeze(process.argv.includes('--check'))
  else verify()
}
