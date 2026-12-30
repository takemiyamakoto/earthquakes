// This lock is separate from the older experiments. Validate their
// digests recursively, but never rewrite their parameters or scores.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { hash } from './clean-lock.mjs'
import { check as earlier } from './score-interactions.mjs'

export const root = 'public/data/support-'
export const json = (path) => JSON.parse(readFileSync(path))
export function store(name, content, check) {
  const bytes = Buffer.from(content)
  if (check) assert.deepEqual(readFileSync(root + name), bytes, name)
  else writeFileSync(root + name, bytes, { flag: 'wx' })
}
const files = [
  'public/data/calibrated-lock.json',
  'public/data/calibrated-score.json',
  'scripts/support-fit.mjs',
  'scripts/support-prior.mjs',
  'scripts/support-sample.mjs',
  'scripts/train-support.mjs',
  'scripts/support-validate.mjs',
  'scripts/score-support.mjs',
  'scripts/support-lock.mjs',
  'src/support.ts',
  'src/support-shift.ts',
  'scripts/support-exposure.mjs',
  'scripts/train-shift.mjs',
  'src/support-maps.ts',
  'src/support-replay.ts',
  root + 'model.json',
  root + 'prior.bin',
]
function manifest() {
  earlier()
  const rule = json(root + 'model.json')
  assert(rule.through === 2023 && rule.count === 29507 && rule.tilt === rule.validation.pick)
  assert(rule.fixed.signed.every((x) => x === 0) && rule.fixed.evidence.every((x) => x === 0))
  assert(rule.model.signed.some((x) => x !== 0))
  const before = rule.validation.windows.at(-1).scores[rule.tilt === 20 ? 1 : 0].full
  const after = rule.shift.results.full
  assert.equal(rule.shift.use, after.hits > before.hits && after.log > before.log / before.n)
  assert.equal(Boolean(rule.shift.final), rule.shift.use)
  return {
    training: [2004, 2023],
    development: [2004, 2015],
    validation: [2016, 2023],
    replay: [2024, 2025],
    target:
      'First M4.8+ origin per cell per UTC month, then exclude depth exactly 10 km. Eligible cells only. Earlier same-month occupied cells excluded before ranking. No test depths in issued maps.',
    selection:
      'Prefer a strict validation win on both metrics over the earlier calibrated forecast and the four matched controls, then maximize mean log plus five times hit fraction. Add the recent reporting correction only if both scores improve against the chosen model on 2022–23. Refitting ends in 2023.',
    verdict:
      'Strictly beat every available matched model on hits at 3667 / 73336 cells AND mean natural log probability on the same events. Previously inspected replay years are exploratory.',
    hashes: Object.fromEntries(files.map((p) => [p, hash(p)])),
  }
}
export function verify() {
  assert.deepEqual(json(root + 'lock.json'), manifest())
}
async function freeze(check) {
  const { pool } = await import('./support-validate.mjs')
  const { prehistory, folder } = await import('./support-prior.mjs')
  const validation = pool()
  const fit = json(folder + 'models-' + validation.pick + '.json')
  const { historySha256 } = await import('./clean-prior.mjs')
  const { labelsSha256 } = await import('./clean-labels.mjs')
  const { decision } = await import('./train-shift.mjs')
  const shift = decision()
  const model = { ...fit, validation, shift, historySha256, labelsSha256 }
  store('model.json', JSON.stringify(model, null, 2) + '\n', check)
  store('prior.bin', prehistory(2024).buffer, check)
  store('lock.json', JSON.stringify(manifest(), null, 2) + '\n', check)
  verify()
  console.log('Tilt', fit.tilt, 'lock', hash(root + 'lock.json'))
}
if (import.meta.main) {
  if (process.argv[2] === 'freeze') await freeze(process.argv.includes('--check'))
  else verify()
}
