import { createHash } from 'node:crypto'
import { constants, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { tmpdir } from 'node:os'
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Cells } from '../src/outlook.ts'
import { replayResidual, scoreResidual } from '../scripts/score-residual.mjs'
import { scoreFootprint } from '../scripts/score-footprint.mjs'

const file = (name) => new URL('../' + name, import.meta.url)
const bytes = (name) => readFileSync(file(name))
const sha = (x) => createHash('sha256').update(x).digest('hex')
const data = 'public/data/'
const directional = 'research/directional/results/'
const src = 'research/footprint/src/'
const study = {
  area: 0.05,
  bands: 240,
  issue: 2024,
  through: 2025,
  minimum: 4.8,
  trainingThrough: 2015,
  validationThrough: 2023,
  trainingTargetsAtIssue: 0,
  order: ['residual', 'fixed', 'noGeometry', 'muted'],
  effects: ['logIntensity', 'logRank', 'geometryIntensity', 'geometryRank'],
}
const grid = new Cells(240)
const width = grid.n * 4
function map(a = 1, b = 1) {
  const p = Buffer.alloc(width)
  const i = grid.index(0, 180),
    j = grid.index(0, 0)
  for (let k = 0; k < grid.n; k++)
    p.writeFloatLE((k === i ? a : k === j ? b : 1) / (grid.n - 2 + a + b), k * 4)
  return p
}

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'atlas-residual-'))
  t.after(() => rmSync(root, { recursive: true, force: true }))
  const path = (name) => {
    const p = join(root, name)
    mkdirSync(dirname(p), { recursive: true })
    return p
  }
  const put = (name, content) => writeFileSync(path(name), content)
  const copy = (name) => copyFileSync(file(name), path(name), constants.COPYFILE_FICLONE)
  const previous = JSON.parse(bytes(data + 'frontier-lock.json'))
  for (const name of [
    ...Object.keys(previous.priorSha256),
    ...Object.keys(previous.dependencySha256),
    data + 'frontier-lock.json',
    data + 'frontier-model.json',
    data + 'frontier.bin',
    directional + 'model.json',
    directional + 'freeze.json',
    directional + 'maps.bin',
    'data/catalog.meta.json',
    'scripts/score-frontier.mjs',
    'scripts/setup-makoto.sh',
    'research/footprint/Cargo.toml',
    'research/footprint/Cargo.lock',
    data + 'frontier-details.bin',
    'research/patches/Cargo.toml',
    ...['lib', 'linalg', 'patch', 'regress', 'parallel'].map((k) => 'research/patches/src/' + k + '.rs'),
    ...['grid', 'data', 'geo'].map((k) => 'research/atlas/src/' + k + '.rs'),
  ])
    copy(name)
  for (const name of [
    data + 'frontier-lock.json',
    data + 'mixture-lock.json',
    data + 'density-lock.json',
    'research/footprint/network/network-lock.json',
  ]) {
    const prefix = name.startsWith(data) ? src + 'bin/' : src
    for (const source of Object.keys(JSON.parse(bytes(name)).sourceSha256)) copy(prefix + source)
  }
  put(src + 'bin/residual.rs', '// test program')
  put(src + 'bin/residual/learn.rs', '// test gradients')
  const maps = Buffer.concat([map(5, 2), map(), map(1, 3), map(3, 2)])
  const terms = Buffer.alloc(width * 4)
  terms.writeFloatLE(-0.25, width)
  put(data + 'residual.bin', maps)
  put(data + 'residual-effects.bin', terms)
  put(data + 'residual-model.json', JSON.stringify(study))
  return { root, maps, terms, path, put, copy }
}

test('residual fixture freezes once without catalog or prior results and detects drift before scoring', (t) => {
  const { root, path, put, copy } = fixture(t)
  replayResidual(root, true)
  assert.throws(() => replayResidual(root, true), { code: 'EEXIST' })
  for (const name of [
    data + 'residual.bin',
    data + 'residual-model.json',
    data + 'residual-effects.bin',
    src + 'bin/residual.rs',
    src + 'bin/residual/learn.rs',
    'research/patches/src/regress.rs',
  ]) {
    const old = readFileSync(path(name))
    put(name, 'changed')
    assert.throws(() => replayResidual(root), /changed since the freeze/)
    put(name, old)
  }
  for (const name of [
    src + 'bin/frontier/inputs.rs',
    'scripts/score-frontier.mjs',
    data + 'frontier.bin',
    directional + 'maps.bin',
  ]) {
    put(name, 'changed')
    assert.throws(() => replayResidual(root), /Unexpected (earlier dependency|prior forecast)/)
    copy(name)
  }
  // All named earlier pairs must match the published bytes before replay
  // attempts to open a deliberately absent catalog.
  copy(data + 'frontier-score.json')
  assert.throws(
    () => replayResidual(root),
    (e) => e.code === 'ENOENT' && e.path === join(root, 'data/catalog.csv'),
  )
})

test('residual fixture rejects future labels, swapped terms and invalid map values before freezing', (t) => {
  const { root, put, maps, terms } = fixture(t)
  for (const update of [
    { trainingTargetsAtIssue: 1 },
    { validationThrough: 2024 },
    { order: study.order.toReversed() },
    { effects: study.effects.toReversed() },
  ]) {
    put(data + 'residual-model.json', JSON.stringify({ ...study, ...update }))
    assert.throws(() => replayResidual(root, true), /Unexpected residual forecast/)
  }
  put(data + 'residual-model.json', JSON.stringify(study))
  put(data + 'residual-effects.bin', terms.subarray(4))
  assert.throws(() => replayResidual(root, true), /Incomplete residual contributions/)
  for (const v of [4.5, NaN]) {
    const bad = Buffer.from(terms)
    bad.writeFloatLE(v, width)
    put(data + 'residual-effects.bin', bad)
    assert.throws(() => replayResidual(root, true), /Invalid residual contribution/)
  }
  put(data + 'residual-effects.bin', terms)
  for (const v of [0, Infinity, 1]) {
    const bad = Buffer.from(maps)
    bad.writeFloatLE(v, width)
    put(data + 'residual.bin', bad)
    assert.throws(() => replayResidual(root, true), /Invalid probability|Unnormalized map/)
  }
})

test('residual keeps the paired scoring rule, comparator names and antimeridian example counts', () => {
  const catalog = [
    'id,time,latitude,longitude,depth,mag,place',
    'b,2024-03-30T12:00:00.000Z,0,-180,10,4.8,Second',
    'a,2024-03-30T10:00:00.000Z,0,180,40,5,First',
    'c,2025-04-01T10:00:00.000Z,0,0,3,5,Third',
    'd,2025-04-10T11:00:00.000Z,0,1,40,4.7,Small',
  ].join('\n')
  const residual = map(4, 1),
    starting = map(1, 2)
  const report = scoreResidual(
    {
      residual,
      starting,
      frontier: map(),
      muted: residual,
      fixed: starting,
      noGeometry: map(),
      mixture: starting,
      shuffle1: starting,
      conditionalShuffle01: starting,
      directional: starting,
    },
    catalog,
  )
  const original = scoreFootprint(study, Buffer.concat([residual, starting]), catalog, true)
  const s = report.comparisons.starting
  assert.deepEqual(s.bootstrap, original.bootstrap)
  for (const k of ['events', 'hits', 'gain', 'mapSha256', 'historyHits', 'geometryOnly', 'historyOnly'])
    assert.equal(s[k], original[k])
  assert.equal(s.firstPerMonth.events, 2)
  assert.equal(s.independent.events, 2)
  assert.equal(s.withoutTen.events, 2)
  assert.equal(report.groups.baselines.count, 4)
  assert.equal(report.groups.ablations.count, 3)
  assert.equal(report.groups.all.count, 9)
  assert.equal(report.examples.starting.gained.id, 'a')
  assert.equal(report.examples.starting.gained.events, 2)
  assert.equal(report.examples.starting.lost.id, 'c')
  assert.equal(report.examples.starting.worstLog.id, 'c')
  assert.equal(report.examples.muted.lost, null)
  assert.equal(report.examples.muted.bestLog, null)
  assert.equal(report.comparisons.muted.beatsBoth, false)
  assert.deepEqual(report.groups.ablations.bestLog, ['muted'])
  assert.equal(report.comparisons.frontier.historyHits, 0)
})

test('the published residual fit keeps selection and refitting before the test window', () => {
  const model = JSON.parse(bytes(data + 'residual-model.json'))
  for (const [name, value] of Object.entries(study)) assert.deepEqual(model[name], value)
  const { windows, validation } = model
  assert.equal(windows.length, 11)
  for (const [i, w] of windows.entries()) {
    assert.equal(w.issue, 2004 + 2 * i)
    assert.equal(w.through, w.issue - 1)
    if (w.issue < study.issue) assert.ok(w.months > 0 && w.months <= w.events)
    else assert.deepEqual([w.events, w.months], [0, 0])
  }
  const count = (rows) => rows.reduce((total, r) => total + r.events, 0)
  assert.equal(count(windows.slice(0, 6)), model.trainingEvents)
  assert.equal(count(windows.slice(6, 10)), model.validationEvents)
  assert.equal(count(windows), model.refitEvents)
  const selected = validation.trials[validation.selected]
  assert.deepEqual(selected.scale, model.scale)
  assert.equal(selected.merit, Math.max(...validation.trials.map((t) => t.merit)))
  assert.equal(selected.total.events, model.validationEvents)
  assert.deepEqual(
    selected.pairs.map((p) => p.events),
    windows.slice(6, 10).map((w) => w.events),
  )
})

test('the published residual report pairs the frozen maps with all distinct static comparators', () => {
  const report = JSON.parse(bytes(data + 'residual-score.json'))
  const lock = JSON.parse(bytes(data + 'residual-lock.json'))
  for (const [k, v] of Object.entries(lock)) assert.deepEqual(report[k], v)
  const maps = bytes(data + 'residual.bin')
  assert.equal(lock.catalogSha256, sha(bytes('data/catalog.csv')))
  assert.equal(lock.scorerSha256, sha(bytes('scripts/score-residual.mjs')))
  assert.equal(lock.mapsSha256, sha(maps))
  assert.equal(lock.effectsSha256, sha(bytes(data + 'residual-effects.bin')))
  assert.equal(lock.modelSha256, sha(bytes(data + 'residual-model.json')))
  for (const [k, digest] of Object.entries(lock.sourceSha256))
    assert.equal(sha(bytes(src + 'bin/' + k)), digest)
  for (const [k, digest] of Object.entries(lock.dependencySha256)) assert.equal(sha(bytes(k)), digest)

  const pairHash = (raw, i) =>
    sha(Buffer.concat([maps.subarray(0, width), raw.subarray(i * width, (i + 1) * width)]))
  const hashes = new Set()
  for (const [path, digest] of Object.entries(lock.priorSha256)) {
    const old = bytes(path)
    assert.equal(sha(old), digest)
    if (!path.endsWith('.bin')) continue
    const count = path === data + 'trust.bin' ? 2 : old.length / width
    for (let i = 0; i < count; i++) hashes.add(pairHash(old, i))
  }
  assert.equal(hashes.size, 149)
  const { comparisons, groups, examples } = report
  const { starting } = comparisons
  const previous = bytes(data + 'frontier.bin')
  for (const [i, key] of ['frontier', 'frontierFixed', 'frontierPlain', 'starting'].entries())
    assert.equal(comparisons[key].mapSha256, pairHash(previous, i))
  for (const [name, pair] of Object.entries(comparisons)) {
    const i = study.order.indexOf(name)
    if (i > 0) assert.equal(pair.mapSha256, pairHash(maps, i))
    else assert.ok(hashes.delete(pair.mapSha256), name)
    assert.equal(pair.catalogSha256, lock.catalogSha256)
    assert.equal(pair.events, starting.events)
    assert.equal(pair.hits, starting.hits)
    assert.equal(pair.logScore, starting.logScore)
    assert.equal(pair.hits - pair.historyHits, pair.geometryOnly - pair.historyOnly)
    assert.ok(Math.abs(pair.logScore - pair.historyLogScore - pair.gain) < 1e-10)
    assert.equal(pair.beatsBoth, pair.hits > pair.historyHits && pair.gain > 0)
    assert.equal(
      pair.positiveIntervals,
      pair.bootstrap.interval[0] > 0 && pair.bootstrap.hitRateInterval[0] > 0,
    )
  }
  assert.equal(hashes.size, 0)
  for (const [key, count] of Object.entries({
    regular: 44,
    baselines: 41,
    ablations: 3,
    robustShuffles: 9,
    conditionalShuffles: 99,
    all: 152,
  }))
    assert.equal(groups[key].count, count)
  assert.equal(Object.keys(comparisons).length, groups.all.count)
  assert.deepEqual(
    report.failed,
    Object.keys(comparisons).filter((k) => !comparisons[k].beatsBoth),
  )
  assert.equal(report.allBeaten, !report.failed.length)
  assert.equal(report.allPositiveIntervals, groups.all.positiveIntervals === groups.all.count)
  for (const key of ['starting', 'frontier', 'noGeometry', 'muted']) {
    const { gained, gainedCells, lost, lostCells } = examples[key]
    const s = comparisons[key]
    assert.equal(Boolean(gained), s.geometryOnly > 0)
    assert.equal(Boolean(lost), s.historyOnly > 0)
    if (gained) {
      assert.ok(gained.rank <= s.selected && gained.historyRank > s.selected)
      assert.ok(gained.events + gainedCells - 1 <= s.geometryOnly)
    }
    if (lost) {
      assert.ok(lost.rank > s.selected && lost.historyRank <= s.selected)
      assert.ok(lost.events + lostCells - 1 <= s.historyOnly)
    }
  }
})

test('the published directional supplement uses only the same static sample and five percent cutoff', () => {
  const {
    supplement,
    comparisons: { starting },
  } = JSON.parse(bytes(data + 'residual-score.json'))
  const source = bytes(directional + 'score.json')
  const { areas, pooled } = JSON.parse(source).static
  const j = areas.indexOf(study.area)
  assert.equal(sha(source), supplement.scoreSha256)
  assert.equal(supplement.area, study.area)
  assert.equal(supplement.events, starting.events)
  assert.equal(pooled.events, starting.events)
  const wonHits = (m) => m.hits[j] < starting.hits
  const wonLog = (m) => m.meanLog < starting.logScore
  const wonBoth = (m) => wonHits(m) && wonLog(m)
  const shuffles = Object.entries(pooled.models)
    .filter(([k]) => k.startsWith('shuffle'))
    .map(([, m]) => m)
  const summary = supplement.directionalShuffles
  assert.equal(shuffles.length, 999)
  assert.equal(summary.count, shuffles.length)
  assert.equal(summary.hitWins, shuffles.filter(wonHits).length)
  assert.equal(summary.logWins, shuffles.filter(wonLog).length)
  assert.equal(summary.wins, shuffles.filter(wonBoth).length)
  for (const name of ['coarseOnly', 'localOnly', 'quarterStep']) {
    const model = pooled.models[name],
      variant = supplement.variants[name]
    assert.equal(variant.historyHits, model.hits[j])
    assert.equal(variant.historyLogScore, model.meanLog)
    assert.equal(variant.beatsBoth, wonBoth(model))
  }
})

const field = (buffer, index) =>
  Float64Array.from({ length: grid.n }, (_, i) => buffer.readFloatLE(index * width + i * 4))
const sum = (v) => v.reduce((a, b) => a + b, 0)
const k = Math.ceil(grid.n * study.area)
function order(p) {
  return Array.from(p.keys()).sort((i, j) => Math.fround(p[j]) - Math.fround(p[i]) || i - j)
}

// The smallest change of intensity consistent with the chosen area transfers
// exactly as much mass into the selected cells as it removes outside them.
function checkProjection(intensity, rank, issued, muted = false) {
  const chosen = new Uint8Array(grid.n)
  const ids = order(issued)
  for (const i of ids.slice(0, k)) chosen[i] = 1
  const top = order(rank).slice(0, k)
  if (muted) {
    // Subtracting two exported Float32 shifts to recover the muted rank
    // can round a near tie at the boundary in either direction.
    const lowest = Math.min(...ids.slice(0, k).map((i) => rank[i]))
    assert.ok(ids.slice(k).every((i) => rank[i] <= lowest * (1 + 1e-6)))
  } else assert.ok(top.every((i) => chosen[i]))
  const adjusted = (v, i, t) => (chosen[i] ? Math.max(v, t * 1.000001) : Math.min(v, t))
  let low = 0,
    high = intensity.reduce((a, v) => Math.max(a, v))
  for (let b = 0; b < 50; b++) {
    const t = (low + high) / 2
    const delta = intensity.reduce((net, v, i) => net + (adjusted(v, i, t) - v), 0)
    if (delta > 0) high = t
    else low = t
  }
  const p = intensity.map((v, i) => adjusted(v, i, high))
  const z = sum(p)
  const maxError = p.reduce((worst, v, i) => Math.max(worst, Math.abs(v / z / issued[i] - 1)), 0)
  assert.ok(maxError < (muted ? 1e-6 : 1e-7), 'maximum relative map error ' + maxError)
}

test('the earlier combined map uses incremental depth for area and depth statistics for intensity', () => {
  checkProjection(
    field(bytes(data + 'density.bin'), 4),
    field(bytes(data + 'frontier-details.bin'), 0),
    field(bytes(data + 'frontier.bin'), 3),
  )
})

test('the published log shifts reconstruct the full and muted residual forecasts on the same two input maps', () => {
  const maps = bytes(data + 'residual.bin')
  const terms = bytes(data + 'residual-effects.bin')
  assert.equal(terms.length, width * 4)
  const effects = study.effects.map((_, i) => field(terms, i))
  for (const v of effects) assert.ok(v.every((x) => Math.abs(x) <= 4))
  const stats = field(bytes(data + 'density.bin'), 4)
  const incremental = field(bytes(data + 'frontier-details.bin'), 0)
  for (const muted of [false, true]) {
    function corrected(base, j) {
      const shifts = effects[j].map((a, i) => a - (muted ? effects[j + 2][i] : 0))
      if (!shifts.some((x) => x !== 0)) return base
      const values = base.map((p, i) => p * Math.exp(shifts[i]))
      const z = sum(values)
      return values.map((v) => v / z)
    }
    checkProjection(corrected(stats, 0), corrected(incremental, 1), field(maps, muted ? 3 : 0), muted)
  }
})
