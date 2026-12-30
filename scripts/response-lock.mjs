// Record the fitted 2023 coefficients and issuance code before scoring.
// The 2024–25 catalog and every score are deliberately absent here.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const file = 'public/data/response-model.json'
const lock = 'public/data/response-lock.json'
const hash = (path) => createHash('sha256').update(read(path)).digest('hex')
export function verify(model) {
  assert.equal(model.through, 2023)
  assert.equal(model.validationThrough, 2015)
  assert.deepEqual(
    model.training,
    Array.from({ length: 10 }, (_, i) => 2004 + 2 * i),
  )
  assert.deepEqual(model.targets, [6180, 7060, 6414, 8679, 6294, 5959, 5726, 6162, 6532, 6245])
  assert.equal(Object.keys(model.trainingFiles).length, 31)
  for (const [path, digest] of Object.entries(model.code)) assert.equal(hash(path), digest, path)
  assert(
    read('scripts/setup-makoto.sh')
      .toString()
      .includes('rev=' + model.pin),
  )
  for (const name of ['response', 'plain', 'isotropic']) {
    for (const kind of ['early', 'models']) {
      const b = model[kind][name]
      for (const k of ['fast', 'slow', 'shape', 'spatial'])
        assert(b[k].length === 13 && b[k].every(Number.isFinite))
      assert.equal(
        b.shape.some((x) => x !== 0),
        name === 'response',
      )
      if (name === 'isotropic') {
        for (const k of ['fast', 'slow']) assert(b[k].slice(9).every((x) => x === 0))
        assert(b.spatial.slice(10).every((x) => x === 0))
      }
    }
    const rows = model.validation[name]
    assert.deepEqual(
      rows.map((r) => r.events),
      model.targets.slice(-4),
    )
    assert.deepEqual(
      rows.map((r) => r.year),
      model.training.slice(-4),
    )
  }
}
export function checkResponse(write = false) {
  const model = JSON.parse(read(file))
  verify(model)
  const hashes = Object.fromEntries(
    [
      file,
      'public/data/frontier.bin',
      'public/data/discovery-volume.json',
      'scripts/score-response.mjs',
      'scripts/response-lock.mjs',
    ].map((path) => [path, hash(path)]),
  )
  const record = {
    through: 2023,
    start: '2024-01-01',
    endExclusive: '2026-01-01',
    primary: 'response',
    area: 0.05,
    targets: 65251,
    minimum: 4.8,
    criterion: 'Strictly more hits and higher mean log probability than each control on identical events.',
    hashes,
  }
  if (write)
    writeFileSync(new URL('../' + lock, import.meta.url), JSON.stringify(record, null, 2) + '\n', {
      flag: 'wx',
    })
  else assert.deepEqual(JSON.parse(read(lock)), record, 'Response freeze mismatch')
}
if (import.meta.main) checkResponse(process.argv[2] === 'freeze')
