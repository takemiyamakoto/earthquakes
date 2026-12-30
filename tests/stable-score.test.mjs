import { createHash } from 'node:crypto'
import { constants, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { tmpdir } from 'node:os'
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Cells } from '../src/outlook.ts'
import { replayStable, scoreStable } from '../scripts/score-stable.mjs'

const file = (name) => new URL('../' + name, import.meta.url)
const bytes = (name) => readFileSync(file(name))
const sha = (x) => createHash('sha256').update(x).digest('hex')
const data = 'public/data/'
const directional = 'research/directional/results/'
const src = 'research/footprint/src/bin/'
const transfer = 'research/transfer/results/'
const study = {
  area: 0.05,
  bands: 240,
  issue: 2024,
  through: 2025,
  minimum: 4.8,
  trainingThrough: 2015,
  validationThrough: 2023,
  trainingTargetsAtIssue: 0,
  order: ['stable', 'fixed', 'noGeometry', 'muted'],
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
  const root = mkdtempSync(join(tmpdir(), 'atlas-stable-'))
  t.after(() => rmSync(root, { recursive: true, force: true }))
  const path = (name) => {
    const p = join(root, name)
    mkdirSync(dirname(p), { recursive: true })
    return p
  }
  const put = (name, content) => writeFileSync(path(name), content)
  const copy = (name) => copyFileSync(file(name), path(name), constants.COPYFILE_FICLONE)
  const previous = JSON.parse(bytes(data + 'residual-lock.json'))
  const extra = JSON.parse(bytes(transfer + 'freeze.json'))
  const files = new Set([
    ...Object.keys(previous.priorSha256),
    ...Object.keys(previous.dependencySha256),
    ...Object.keys(previous.sourceSha256).map((k) => src + k),
    ...Object.keys(extra.sourceSha256),
    data + 'residual-lock.json',
    data + 'residual-model.json',
    data + 'residual.bin',
    data + 'residual-effects.bin',
    data + 'residual-ablations.bin',
    transfer + 'model.json',
    transfer + 'maps.bin',
    transfer + 'freeze.json',
    'research/transfer/design.json',
    'scripts/score-residual.mjs',
    'research/footprint/examples/residual_validation.rs',
    'data/catalog.meta.json',
  ])
  for (const path of files) copy(path)
  put(src + 'stable.rs', '// test program')
  put(src + 'stable/fit.rs', '// test gradients')
  const maps = Buffer.concat([map(5, 2), map(), map(1, 3), map(3, 2)])
  const terms = Buffer.alloc(width * 4)
  terms.writeFloatLE(-0.25, width)
  put(data + 'stable.bin', maps)
  put(data + 'stable-effects.bin', terms)
  put(data + 'stable-model.json', JSON.stringify(study))
  return { root, maps, terms, path, put, copy }
}

test('stable fixture locks before reports and observations, verifies all earlier labels and detects drift', (t) => {
  const { root, path, put, copy } = fixture(t)
  replayStable(root, true)
  assert.throws(() => replayStable(root, true), { code: 'EEXIST' })
  for (const name of [
    data + 'stable.bin',
    data + 'stable-model.json',
    data + 'stable-effects.bin',
    src + 'stable.rs',
    src + 'stable/fit.rs',
  ]) {
    const old = readFileSync(path(name))
    put(name, 'changed')
    assert.throws(() => replayStable(root), /changed since the freeze/)
    put(name, old)
  }
  for (const name of [
    src + 'residual/time.rs',
    'scripts/score-residual.mjs',
    data + 'residual-ablations.bin',
    transfer + 'maps.bin',
  ]) {
    put(name, 'changed')
    assert.throws(() => replayStable(root), /Unexpected (earlier dependency|prior forecast)/)
    copy(name)
  }
  for (const name of [data + 'residual-score.json', directional + 'score.json', transfer + 'score.json']) {
    put(name, 'changed')
    assert.throws(() => replayStable(root), /Changed prior report/)
    copy(name)
  }
  assert.throws(
    () => replayStable(root),
    (e) => e.code === 'ENOENT' && e.path === join(root, 'data/catalog.csv'),
  )
  put('data/catalog.csv', 'changed')
  assert.throws(() => replayStable(root), /Catalog changed/)
})
test('stable fixture rejects future labels, swapped terms and invalid map values before freezing', (t) => {
  const { root, put, maps, terms } = fixture(t)
  for (const update of [
    { trainingTargetsAtIssue: 1 },
    { validationThrough: 2024 },
    { order: study.order.toReversed() },
    { effects: study.effects.toReversed() },
  ]) {
    put(data + 'stable-model.json', JSON.stringify({ ...study, ...update }))
    assert.throws(() => replayStable(root, true), /Unexpected stable forecast/)
  }
  put(data + 'stable-model.json', JSON.stringify(study))
  put(data + 'stable-effects.bin', terms.subarray(4))
  assert.throws(() => replayStable(root, true), /Incomplete stable contributions/)
  for (const v of [4.5, NaN]) {
    const bad = Buffer.from(terms)
    bad.writeFloatLE(v, width)
    put(data + 'stable-effects.bin', bad)
    assert.throws(() => replayStable(root, true), /Invalid stable contribution/)
  }
  put(data + 'stable-effects.bin', terms)
  for (const v of [0, Infinity, 1]) {
    const bad = Buffer.from(maps)
    bad.writeFloatLE(v, width)
    put(data + 'stable.bin', bad)
    assert.throws(() => replayStable(root, true), /Invalid probability|Unnormalized map/)
  }
})

test('stable ranks ties correctly and separates paired diagnostics from the baselines', () => {
  const catalog = [
    'id,time,latitude,longitude,depth,mag,place',
    'b,2024-03-30T12:00:00.000Z,0,-180,10,4.8,Second',
    'a,2024-03-30T10:00:00.000Z,0,180,40,5,First',
    'c,2025-04-01T10:00:00.000Z,0,0,3,5,Third',
    'd,2025-04-10T11:00:00.000Z,0,1,40,4.7,Small',
  ].join('\n')
  const stable = map(4, 1),
    starting = map(1, 2)
  const { groups, comparisons, examples } = scoreStable(
    {
      stable,
      starting,
      residual: starting,
      frontier: map(),
      muted: stable,
      fixed: starting,
      noGeometry: map(),
      transportMuted: map(1, 3),
      directTermsMuted: map(3, 2),
      transfer: starting,
      shuffle1: starting,
      conditionalShuffle01: starting,
    },
    catalog,
  )
  assert.equal(groups.all.count, 11)
  assert.equal(groups.regular.count, 7)
  assert.equal(groups.baselines.count, 4)
  assert.equal(groups.ablations.count, 3)
  assert.equal(groups.diagnostics.count, 2)
  assert.equal(groups.robustShuffles.count, 1)
  assert.equal(groups.conditionalShuffles.count, 1)
  assert.deepEqual(groups.diagnostics.mostHits, ['directTermsMuted'])
  assert.equal(groups.baselines.hits, 1)
  assert.equal(comparisons.residual.historyHits, 1)
  assert.equal(comparisons.frontier.historyHits, 0)
  assert.equal(comparisons.starting.geometryOnly, 2)
  assert.equal(comparisons.starting.historyOnly, 1)
  assert.equal(comparisons.starting.firstPerMonth.events, 2)
  assert.equal(comparisons.starting.independent.events, 2)
  assert.equal(comparisons.starting.withoutTen.events, 2)
  assert.deepEqual(comparisons.starting.bootstrap, comparisons.residual.bootstrap)
  assert.deepEqual(comparisons.muted.bootstrap.hitRateInterval, [0, 0])
  assert.equal(comparisons.muted.beatsBoth, false)
  assert.equal(examples.residual.gained.id, 'a')
  assert.equal(examples.residual.gained.events, 2)
  assert.equal(examples.residual.lost.id, 'c')
  assert.equal(examples.muted.bestLog, null)
})

test('the published stable forecast uses only earlier years for fitting, validation and final refit', () => {
  const m = JSON.parse(bytes(data + 'stable-model.json'))
  for (const [key, value] of Object.entries(study)) assert.deepEqual(m[key], value)
  assert.equal(m.windows.length, 11)
  for (const [i, w] of m.windows.entries()) {
    assert.equal(w.issue, 2004 + 2 * i)
    assert.equal(w.through, w.issue - 1)
    if (w.issue < study.issue) assert.ok(w.months > 0 && w.months <= w.events)
    else assert.deepEqual([w.events, w.months], [0, 0])
  }
  const count = (rows) => rows.reduce((n, w) => n + w.events, 0)
  assert.equal(count(m.windows.slice(0, 6)), m.trainingEvents)
  assert.equal(count(m.windows.slice(6, 10)), m.validationEvents)
  assert.equal(m.validation.events, m.validationEvents)
  assert.equal(count(m.windows), m.refitEvents)
})

test('the published stable report includes every distinct archived pair and separates 49 baselines', () => {
  const lock = JSON.parse(bytes(data + 'stable-lock.json'))
  const report = JSON.parse(bytes(data + 'stable-score.json'))
  const maps = bytes(data + 'stable.bin')
  for (const [key, value] of Object.entries(lock)) assert.deepEqual(report[key], value)
  assert.equal(lock.catalogSha256, sha(bytes('data/catalog.csv')))
  assert.equal(lock.mapsSha256, sha(maps))
  assert.equal(lock.effectsSha256, sha(bytes(data + 'stable-effects.bin')))
  assert.equal(lock.modelSha256, sha(bytes(data + 'stable-model.json')))
  assert.equal(lock.scorerSha256, sha(bytes('scripts/score-stable.mjs')))
  for (const [k, d] of Object.entries(lock.sourceSha256)) assert.equal(sha(bytes(src + k)), d)
  for (const [k, d] of Object.entries({ ...lock.dependencySha256, ...lock.deferredSha256 }))
    assert.equal(sha(bytes(k)), d)

  const { comparisons, groups, examples } = report
  const pairHash = (raw, i) =>
    sha(Buffer.concat([maps.subarray(0, width), raw.subarray(width * i, width * (i + 1))]))
  const paired = new Set()
  const labels = {
    [data + 'residual.bin']: ['residual', 'residualFixed', 'residualPlain', 'residualMuted'],
    [data + 'residual-ablations.bin']: ['transportMuted', 'directTermsMuted'],
    [transfer + 'maps.bin']: ['transfer', 'transferHistory', 'transferFixed', 'transferSummary'],
    [data + 'frontier.bin']: ['frontier', 'frontierFixed', 'frontierPlain', 'starting'],
  }
  for (const [path, digest] of Object.entries(lock.priorSha256)) {
    const old = bytes(path)
    assert.equal(sha(old), digest)
    if (!path.endsWith('.bin')) continue
    const count = path === data + 'trust.bin' ? 2 : old.length / width
    for (let i = 0; i < count; i++) {
      const key = pairHash(old, i)
      paired.add(key)
      if (labels[path]) assert.equal(comparisons[labels[path][i]].mapSha256, key)
    }
  }
  assert.equal(paired.size, 159)
  const previous = JSON.parse(bytes(data + 'residual-score.json')).comparisons
  const oldNames = { residualFixed: 'fixed', residualPlain: 'noGeometry', residualMuted: 'muted' }
  for (const [key, s] of Object.entries(comparisons)) {
    const i = study.order.indexOf(key)
    if (i > 0) assert.equal(s.mapSha256, pairHash(maps, i))
    else {
      assert.ok(paired.delete(s.mapSha256), key)
      const prior = previous[oldNames[key] ?? key]
      if (prior) {
        assert.equal(s.historyHits, prior.historyHits)
        assert.equal(s.historyLogScore, prior.historyLogScore)
      }
    }
    assert.equal(s.catalogSha256, lock.catalogSha256)
    assert.equal(s.events, previous.starting.events)
    assert.equal(s.hits, comparisons.starting.hits)
    assert.equal(s.logScore, comparisons.starting.logScore)
    assert.equal(s.hits - s.historyHits, s.geometryOnly - s.historyOnly)
    assert.ok(Math.abs(s.logScore - s.historyLogScore - s.gain) < 1e-10)
    assert.equal(s.beatsBoth, s.hits > s.historyHits && s.gain > 0)
    assert.equal(s.positiveIntervals, s.bootstrap.interval[0] > 0 && s.bootstrap.hitRateInterval[0] > 0)
  }
  assert.equal(paired.size, 0)
  assert.equal(comparisons.residual.historyHits, previous.starting.hits)
  assert.equal(comparisons.residual.historyLogScore, previous.starting.logScore)
  for (const [key, n] of Object.entries({
    baselines: 49,
    ablations: 3,
    regular: 52,
    diagnostics: 2,
    robustShuffles: 9,
    conditionalShuffles: 99,
    all: 162,
  }))
    assert.equal(groups[key].count, n)
  const keys = Object.keys(comparisons)
  assert.equal(keys.length, groups.all.count)
  const baselines = keys.filter(
    (k) =>
      !study.order.includes(k) &&
      !k.toLowerCase().includes('shuffle') &&
      !labels[data + 'residual-ablations.bin'].includes(k),
  )
  assert.equal(baselines.length, 49)
  assert.equal(groups.baselines.wins, baselines.filter((k) => comparisons[k].beatsBoth).length)
  assert.equal(groups.baselines.hits, Math.max(...baselines.map((k) => comparisons[k].historyHits)))
  assert.equal(groups.baselines.logScore, Math.max(...baselines.map((k) => comparisons[k].historyLogScore)))
  assert.deepEqual(
    report.failed,
    keys.filter((k) => !comparisons[k].beatsBoth),
  )
  assert.equal(report.allBeaten, !report.failed.length)
  assert.equal(report.allPositiveIntervals, groups.all.positiveIntervals === keys.length)
  for (const key of ['starting', 'residual', 'noGeometry', 'muted']) {
    const { gained, lost } = examples[key],
      s = comparisons[key]
    assert.equal(Boolean(gained), s.geometryOnly > 0)
    assert.equal(Boolean(lost), s.historyOnly > 0)
    if (gained) assert.ok(gained.rank <= s.selected && gained.historyRank > s.selected)
    if (lost) assert.ok(lost.rank > s.selected && lost.historyRank <= s.selected)
  }
})

test('the published static supplements match the six score-only variants and both sets of 999 shuffles', () => {
  const {
    supplement: s,
    comparisons: { starting },
  } = JSON.parse(bytes(data + 'stable-score.json'))
  assert.equal(s.area, study.area)
  assert.equal(s.events, starting.events)
  for (const [path, digest, variants, summary] of [
    [directional, s.scoreSha256, s.variants, s.directionalShuffles],
    [transfer, s.transferScoreSha256, s.transferVariants, s.transferShuffles],
  ]) {
    const raw = bytes(path + 'score.json')
    assert.equal(sha(raw), digest)
    const { areas, pooled } = JSON.parse(raw).static
    const j = areas.indexOf(study.area)
    assert.equal(pooled.events, s.events)
    const hits = (m) => m.hits[j] < starting.hits
    const log = (m) => m.meanLog < starting.logScore
    const both = (m) => hits(m) && log(m)
    const shuffles = Object.entries(pooled.models)
      .filter(([k]) => k.startsWith('shuffle'))
      .map(([, m]) => m)
    assert.equal(shuffles.length, 999)
    assert.equal(summary.count, shuffles.length)
    assert.equal(summary.hitWins, shuffles.filter(hits).length)
    assert.equal(summary.logWins, shuffles.filter(log).length)
    assert.equal(summary.wins, shuffles.filter(both).length)
    for (const k of ['coarseOnly', 'localOnly', 'quarterStep']) {
      const model = pooled.models[k],
        variant = variants[k]
      assert.equal(variant.historyHits, model.hits[j])
      assert.equal(variant.historyLogScore, model.meanLog)
      assert.equal(variant.beatsBoth, both(model))
    }
  }
})

function field(raw, j) {
  return Float64Array.from({ length: grid.n }, (_, i) => raw.readFloatLE(j * width + i * 4))
}
function top(p) {
  return Array.from(p.keys()).sort((i, j) => Math.fround(p[j]) - Math.fround(p[i]) || i - j)
}

// Independently recover the projected intensity by reading the ceiling from
// the highest unselected cell. Conservation of total mass determines this
// ceiling. There is no need to reproduce the trainer's binary search.
function checkProjection(intensity, rank, issued, muted) {
  const k = Math.ceil(study.area * grid.n)
  const ids = top(issued)
  const chosen = new Set(ids.slice(0, k))
  if (!muted)
    assert.ok(
      top(rank)
        .slice(0, k)
        .every((i) => chosen.has(i)),
    )
  else {
    // Recovering the muted correction requires subtracting two Float32
    // shifts. Allow a near tie within their rounding error at the boundary.
    const lowest = Math.min(...ids.slice(0, k).map((i) => rank[i]))
    assert.ok(ids.slice(k).every((i) => rank[i] <= lowest * (1 + 1e-6)))
  }
  const t = issued[ids[k]]
  let worst = 0,
    mass = 0
  for (const [i, v] of intensity.entries()) {
    const expected = chosen.has(i) ? Math.max(v, t * 1.000001) : Math.min(v, t)
    worst = Math.max(worst, Math.abs(expected / issued[i] - 1))
    mass += issued[i]
  }
  assert.ok(Math.abs(mass - 1) < 1e-6)
  assert.ok(worst < (muted ? 1e-6 : 2e-7), 'maximum relative map error ' + worst)
}

test('archived combined probabilities agree with the cutoff and fixed-area ranking check', () => {
  checkProjection(
    field(bytes(data + 'density.bin'), 4),
    field(bytes(data + 'frontier-details.bin'), 0),
    field(bytes(data + 'frontier.bin'), 3),
    false,
  )
})

test('the published stable effects reconstruct both the measured and inference-muted maps', () => {
  const maps = bytes(data + 'stable.bin')
  const terms = bytes(data + 'stable-effects.bin')
  assert.equal(terms.length, width * 4)
  const effects = study.effects.map((_, i) => field(terms, i))
  for (const f of effects) assert.ok(f.every((x) => Math.abs(x) <= 4))
  const stats = field(bytes(data + 'density.bin'), 4)
  const incremental = field(bytes(data + 'frontier-details.bin'), 0)
  for (const muted of [false, true]) {
    function corrected(base, j) {
      const shifts = effects[j].map((t, i) => t - (muted ? effects[j + 2][i] : 0))
      if (!shifts.some((x) => x !== 0)) return base
      const p = base.map((v, i) => v * Math.exp(shifts[i]))
      const total = p.reduce((s, v) => s + v, 0)
      return p.map((v) => v / total)
    }
    checkProjection(corrected(stats, 0), corrected(incremental, 1), field(maps, muted ? 3 : 0), muted)
  }
})
