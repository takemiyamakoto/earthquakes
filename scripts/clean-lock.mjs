// Seal the design and fitted parameters before the conditional replay.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { Cells } from '../src/outlook.ts'
import { verify as verifyField } from './novel-lock.mjs'
export const hash = (path) => createHash('sha256').update(readFileSync(path)).digest('hex')
const scripts = [
  'clean-labels',
  'clean-prior',
  'clean-prefix',
  'clean-sample',
  'train-clean',
  'clean-validate',
  'clean-static',
  'score-clean',
  'clean-lock',
]
const root = 'public/data/clean-'
const files = [
  ...scripts.map((k) => 'scripts/' + k + '.mjs'),
  'src/clean-geometry.ts',
  'src/clean-replay.ts',
  'scripts/novel-lock.mjs',
  'public/data/novel-lock.json',
  'public/data/novel-small.bin',
  'public/data/novel-score.json',
  'public/data/novel-paired.json',
  'data/catalog.csv',
  root + 'model.json',
  root + 'prior.bin',
]
const json = (p) => JSON.parse(readFileSync(p))
function manifest() {
  verifyField()
  return {
    training: [2004, 2023],
    development: [2004, 2015],
    validation: [2016, 2023],
    replay: [2024, 2025],
    population:
      'First M4.8+ event per cell per UTC month, then exclude reports at exactly 10 km. Ties use ID order.',
    issuance:
      'At midnight UTC, mask cells occupied on earlier days of the month before normalizing and selecting 3667 of 73336 cells for every model. Test depths are for scoring only.',
    verdict:
      'Strictly higher hits and mean natural log probability than every matched control on the common filtered sample. No selection using replay scores.',
    checks:
      'First including 10 km, first without any pinned depths, years, paired month intervals and unchanged original static rankings.',
    hashes: Object.fromEntries(files.map((p) => [p, hash(p)])),
  }
}
export function verify() {
  assert.deepEqual(json(root + 'lock.json'), manifest())
  const m = json(root + 'model.json')
  assert.equal(m.through, 2023)
  assert.equal(m.count, 29507)
  assert.equal(m.name, m.validation.pick)
  assert(m.fixed.shape.every((x) => x === 0))
  assert(m.model.shape.some((x) => x !== 0))
}
async function freeze(check) {
  const { dir } = await import('./clean-prefix.mjs')
  const { pool } = await import('./clean-validate.mjs')
  const { prior, historySha256 } = await import('./clean-prior.mjs')
  const { labelsSha256 } = await import('./clean-labels.mjs')
  const validation = pool()
  const fit = json(dir + 'models-' + validation.pick + '.json')
  const store = (name, body) => {
    if (check) assert.deepEqual(readFileSync(root + name), Buffer.from(body), name)
    else writeFileSync(root + name, body, { flag: 'wx' })
  }
  store('model.json', JSON.stringify({ ...fit, validation, historySha256, labelsSha256 }, null, 2) + '\n')
  store('prior.bin', Buffer.from(prior(2024, new Cells(240)).buffer))
  store('lock.json', JSON.stringify(manifest(), null, 2) + '\n')
  verify()
  console.log(fit.name, hash(root + 'lock.json'))
}
if (import.meta.main) {
  if (process.argv[2] === 'freeze') await freeze(process.argv.includes('--check'))
  else verify()
}
