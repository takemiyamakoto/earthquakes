import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync } from 'node:fs'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'

const dir = 'research/reliability/'
const previous = 'research/boundary/results/'
const read = file => readFileSync(new URL('../' + file, import.meta.url))
const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const results = name => JSON.parse(read(dir + 'results/' + name + '.json'))
const lock = results('freeze')
const model = results('model')
const score = results('score')
const boundary = JSON.parse(read(previous + 'score.json'))
const controls = ['history', 'fixed', 'summary']
const series = (n, label, width) => Array.from({ length: n }, (_, i) => label + String(i + 1).padStart(width, '0'))
const shuffles = series(999, 'shuffle', 3)
const stages = ['depth', 'dip', 'oriented', 'curvature', 'crossing']
const rotations = series(19, 'rotation', 2)
const areas = [0.02, 0.04, 0.05, 0.06, 0.10]
const digest = /^[0-9a-f]{64}$/
const sum = a => a.reduce((x, y) => x + y, 0)
const close = (x, y) => assert.ok(Math.abs(x - y) < 1e-9, x + ' vs ' + y)
const vector = (a, n) => {
  assert.equal(a.length, n)
  assert.ok(a.every(Number.isFinite))
}
const reports = [score.original, score.tight, score.full.original, score.full.tight]
const tasks = ['static', 'active']
const trainYears = role => model.folds.filter(f => f.role === role)

test('the issue lock covers every study source, forecast, shared baseline and input digest', () => {
  assert.equal(sha(read(dir + 'results/model.json')), lock.modelSha256)
  assert.equal(sha(read(dir + 'results/maps.bin')), lock.mapsSha256)
  assert.equal(sha(read(dir + 'design.json')), lock.designSha256)
  assert.equal(sha(read('data/catalog.csv')), lock.catalogSha256)
  assert.equal(JSON.parse(read('data/catalog.meta.json')).sha256, lock.catalogSha256)
  for (const [file, hash] of Object.entries(lock.sourceSha256))
    assert.equal(sha(read(file)), hash, file)
  const files = readdirSync(new URL('../' + dir + 'src/', import.meta.url), { recursive: true })
  for (const file of [
    'scripts/lock-reliability.mjs', 'scripts/setup-makoto.sh', 'scripts/verify-robust.mjs',
    'research/directional/src/report.rs', 'research/transfer/src/sequences.rs', 'research/patches/src/regress.rs',
    dir + 'Cargo.toml', dir + 'Cargo.lock', ...files.filter(s => s.endsWith('.rs')).map(s => dir + 'src/' + s),
    ...['freeze.json', 'model.json', 'maps.bin', 'score.json'].map(name => previous + name)
  ]) assert.ok(file in lock.sourceSha256, file)
})

test('annual geometry, two-year shared priors and the held-back choices use earlier data', () => {
  assert.equal(model.issue, 2024)
  assert.equal(model.trainingThrough, 2023)
  assert.deepEqual(model.steps, [0, 0.5, 1])
  assert.deepEqual(model.folds.map(f => f.year), Array.from({ length: 20 }, (_, i) => 2004 + i))
  assert.deepEqual(trainYears('gate').map(f => f.year), [2010, 2013, 2016, 2019, 2022])
  assert.deepEqual(trainYears('selection').map(f => f.year), [2011, 2014, 2017, 2020, 2023])
  assert.equal(trainYears('slopes').length, 10)
  assert.equal(sum(model.folds.map(f => f.events)), 65251)
  const walk = model.arms[0].walk
  assert.equal(walk.length, 20)
  for (const [i, f] of model.folds.entries()) {
    assert.equal(f.historyThrough, f.year - 1)
    assert.equal(f.priorThrough, f.year - f.year % 2 - 1)
    assert.ok(f.events > f.cases && f.cases > 0)
    assert.match(f.mapSha256, digest)
    assert.match(f.activeSha256, digest)
    const w = walk[i]
    assert.equal(w.year, f.year)
    assert.equal(w.role, f.role)
    if (i % 2 === 0) {
      assert.deepEqual(w.annual, w.twoYear)
    } else {
      assert.equal(f.mapSha256, model.folds[i - 1].mapSha256)
      for (const key of ['mapStep', 'activeStep']) assert.equal(w.twoYear[key], walk[i - 1].annual[key])
    }
    for (const [task, step, n] of [['static', 'mapStep', f.events], ['active', 'activeStep', f.cases]]) {
      for (const x of [w, w.annual, w.twoYear]) {
        const [hits, log] = x[task]
        assert.ok(Number.isInteger(hits) && hits >= 0 && hits <= n && Number.isFinite(log) && log < 0)
      }
      for (const x of [w.annual, w.twoYear]) {
        if (f.year <= 2014) assert.equal(x[step], 0)
        if (x[step] === 0) assert.deepEqual(x[task], w[task])
      }
    }
  }
})

function choose(trials, length) {
  assert.equal(trials.length, length)
  const years = trainYears('selection').length
  assert.deepEqual(trials[0], { hits: 0, log: 0, wins: 0, years })
  let best = 0
  for (const [i, t] of trials.entries()) {
    assert.equal(t.years, years)
    assert.ok(Number.isInteger(t.hits) && Number.isFinite(t.log))
    assert.ok(Number.isInteger(t.wins) && t.wins >= 0 && t.wins <= years)
    if (t.years < 2 || t.wins * 2 <= t.years || t.log <= 1e-10 || t.hits < 0) continue
    const old = trials[best]
    if (t.hits > old.hits || (t.hits === old.hits && t.log > old.log + 1e-10)) best = i
  }
  return best
}

test('reconstruct every annual calibration choice from the through-2023 records', () => {
  assert.equal(model.firstSeed, 800001)
  assert.equal(model.shuffles, 999)
  assert.equal(model.rotations, rotations.length)
  const order = ['real', ...shuffles, ...series(999, 'tight', 3), ...stages, ...rotations]
  assert.deepEqual(model.arms.map(a => a.name), order)
  const slopes = sum(trainYears('slopes').map(f => f.cases))
  const count = model.arms[0].fit.mix.fit_cases
  assert.ok(count > 0 && count <= slopes)
  const summary = sha(read(previous + 'maps.bin').subarray(12 * model.cells))
  for (const arm of model.arms) {
    const { map, mix, direction, map_cal, active_cal } = arm.fit
    if (arm.name !== 'real') assert.equal(arm.walk, undefined)
    assert.match(arm.mapHash, digest)
    assert.match(arm.fullHash, digest)
    assert.equal(arm.mapStep, choose(map_cal, 3), arm.name)
    assert.equal(arm.activeStep, choose(active_cal, 9), arm.name)
    if (arm.mapStep === 0) assert.equal(arm.mapHash, summary)
    if (arm.mapStep === 2) assert.equal(arm.mapHash, arm.fullHash)
    // Maps do not use the distance gate, so they fit all non-selection years.
    assert.equal(map.years.length, model.folds.length - trainYears('selection').length)
    assert.equal(map.bootstrap.length, 16)
    for (const row of [...map.years, ...map.bootstrap]) vector(row, 16)
    assert.equal(mix.fit_cases, count)
    vector(mix.association, 8)
    vector(mix.distance, 16)
    vector(mix.gate, 6)
    vector(mix.gate_xy, 6)
    assert.equal(mix.gate_xx.length, 6)
    for (const row of mix.gate_xx) vector(row, 6)
    vector(direction.beta, 12)
    if (arm.name === 'depth' || arm.name === 'dip') {
      assert.equal(direction.n, 0)
      assert.ok(direction.beta.every(b => b === 0))
      assert.equal(arm.activeStep % 3, 0)
    } else {
      assert.equal(direction.n, slopes)
    }
  }
  const vectors = model.arms.filter(a => rotations.includes(a.name)).map(a => a.fit.direction.beta)
  assert.equal(new Set(vectors.map(v => JSON.stringify(v))).size, rotations.length)
})

test('recompute 5 area budgets and per-event log scores from all four issued maps', () => {
  const grid = new Cells(240)
  assert.equal(grid.n, model.cells)
  const bytes = read(dir + 'results/maps.bin')
  const width = grid.n * 4
  assert.equal(bytes.length, width * 4)
  assert.ok(bytes.subarray(width).equals(read(previous + 'maps.bin').subarray(width)))
  assert.equal(sha(bytes.subarray(0, width)), model.arms[0].mapHash)
  const events = read('data/catalog.csv').toString().trim().split('\n')
    .map(line => line.split(',', 5)).filter(row => /^202[45]-/.test(row[1]))
    .map(([, time, lat, lon, z]) => ({ year: time.slice(0, 4), cell: grid.index(+lat, +lon), depth: +z }))
  for (const [i, key] of ['real', ...controls].entries()) {
    const p = Array.from({ length: grid.n }, (_, j) => bytes.readFloatLE(i * width + j * 4))
    assert.ok(p.every(v => Number.isFinite(v) && v > 0))
    assert.ok(Math.abs(sum(p) - 1) < 1e-6)
    const ranks = new Uint32Array(grid.n)
    p.map((_, j) => j).sort((a, b) => p[b] - p[a] || a - b).forEach((cell, j) => { ranks[cell] = j + 1 })
    const t = score.original.static
    for (const [sample, rows] of [[t.pooled, events], ...Object.entries(t.years).map(
      ([year, sample]) => [sample, events.filter(e => e.year === year)]
    ), [t.regularDepth, events.filter(e => e.depth !== 10)]]) {
      assert.equal(sample.events, rows.length)
      const result = sample.models[key]
      assert.deepEqual(result.hits, areas.map(area => rows.filter(e => ranks[e.cell] <= Math.ceil(area * grid.n)).length))
      close(result.meanLog, sum(rows.map(e => Math.log(p[e.cell]))) / rows.length)
    }
  }
})

function samples(t) {
  return {
    pooled: t.pooled,
    ...t.years,
    ...Object.fromEntries(t.omitSector.map((s, i) => ['omitSector' + i, s])),
    regularDepth: t.regularDepth,
    ...(t.firstPerMonth ? { firstPerMonth: t.firstPerMonth, independent: t.independent } : {})
  }
}

function same(a, b) {
  assert.deepEqual(a.hits, b.hits)
  close(a.meanLog, b.meanLog)
}

test('the original and tighter shuffle tests share outcomes, real forecasts and archived controls', () => {
  assert.equal(score.informativeStarts, boundary.informativeStarts)
  assert.equal(score.eligibleStarts, boundary.eligibleStarts)
  for (const task of tasks) {
    const old = samples(boundary[task])
    for (const r of reports) {
      const t = r[task]
      assert.deepEqual(Object.keys(t.years), ['2024', '2025'])
      assert.equal(t.omitSector.length, 6)
      assert.equal(sum(t.omitSector.map(row => row.events)), t.pooled.events * 5)
      assert.deepEqual(Object.keys(samples(t)), Object.keys(old))
      for (const [label, sample] of Object.entries(samples(t))) {
        assert.equal(sample.events, old[label].events)
        for (const key of controls) same(sample.models[key], old[label].models[key])
      }
      for (const [name, row] of Object.entries(t.pooled.models)) {
        const [a, b] = Object.values(t.years)
        const [x, y] = [a.models[name], b.models[name]]
        assert.deepEqual(row.hits, x.hits.map((n, j) => n + y.hits[j]))
        close(row.meanLog, (x.meanLog * a.events + y.meanLog * b.events) / t.pooled.events)
      }
    }
    for (const { original, tight } of [score, score.full]) {
      const second = samples(tight[task])
      for (const [key, first] of Object.entries(samples(original[task]))) {
        for (const [name, a] of Object.entries(first.models)) {
          if (!name.startsWith('shuffle')) same(a, second[key].models[name])
        }
      }
    }
  }
})

function distribution(stats, target, values) {
  const { beaten, tied, min, max, mean, median, p } = stats
  assert.ok(Number.isInteger(beaten) && Number.isInteger(tied))
  assert.ok(beaten >= 0 && tied >= 0 && beaten + tied <= 999)
  assert.ok(min <= median && median <= max && min <= mean + 1e-10 && mean <= max + 1e-10)
  close(p, (1000 - beaten) / 1000)
  // All comparisons are strict. These identities also cover reduced samples,
  // for which report.rs stores distributions but omits the per-shuffle scores.
  assert.equal(beaten > 0, target > min)
  assert.equal(beaten === 999, target > max)
  assert.equal(beaten >= 500, target > median)
  assert.equal(beaten + tied >= 500, target >= median)
  if (!values) return
  assert.equal(values.length, 999)
  assert.equal(beaten, values.filter(v => v < target).length)
  assert.equal(tied, values.filter(v => v === target).length)
  close(mean, sum(values) / values.length)
  values.sort((a, b) => a - b)
  assert.deepEqual([min, median, max], [values[0], values[499], values[998]])
}

function shuffleRanks({ models, shuffle, events }, stored) {
  assert.equal(shuffle.count, 999)
  assert.ok(events > 0)
  const real = models.real
  const controls = stored ? shuffles.map(name => models[name]) : null
  for (const s of Object.values(models)) {
    assert.ok(Number.isFinite(s.meanLog) && s.meanLog < 0)
    assert.equal(s.hits.length, 5)
    assert.ok(s.hits.every((n, i) => Number.isInteger(n) && n >= 0 && n <= events && (i === 0 || s.hits[i-1] <= n)))
  }
  distribution(shuffle.meanLog, real.meanLog, controls?.map(s => s.meanLog))
  for (const [i, hits] of real.hits.entries()) {
    const stats = shuffle.hits[i]
    distribution(stats, hits, controls?.map(s => s.hits[i]))
    const both = shuffle.beatenBothByArea[i]
    const a = stats.beaten
    const b = shuffle.meanLog.beaten
    assert.ok(Math.max(0, a + b - 999) <= both && both <= Math.min(a, b))
    if (stored) assert.equal(both, controls.filter(s => s.hits[i] < hits && s.meanLog < real.meanLog).length)
  }
  assert.equal(shuffle.beatenBoth, shuffle.beatenBothByArea[2])
  assert.equal(shuffle.all999, shuffle.beatenBoth === 999)
}

test('reconstruct ranks, paired changes, strict wins and all sensitivity requirements', () => {
  for (const r of reports) {
    for (const task of tasks) {
      const t = r[task]
      assert.deepEqual(t.areas, areas)
      assert.deepEqual(t.selected, areas.map(a => Math.ceil(a * (task === 'static' ? model.cells : 100))))
      const cases = Object.entries(samples(t))
      for (const [label, s] of cases) shuffleRanks(s, ['pooled', '2024', '2025'].includes(label))
      const { models, shuffle, events } = t.pooled
      const pass = shuffle.hits[2].beaten >= 950 && shuffle.meanLog.beaten >= 950
      assert.equal(t.shufflePass, pass)
      assert.equal(t.all999, shuffle.beatenBoth === 999)
      let consistent = pass
      for (const key of [...controls, 'shuffleMedian']) {
        const reference = s => key === 'shuffleMedian'
          ? { hits: s.shuffle.hits.map(d => d.median), meanLog: s.shuffle.meanLog.median }
          : s.models[key]
        const failed = []
        // Check the recorded reasons in protocol order, independent of the
        // numeric year keys' enumeration order in JavaScript objects.
        const rows = samples(t)
        const order = ['pooled', '2024', '2025', ...t.omitSector.map((_, i) => 'omitSector' + i), 'regularDepth']
        if (task === 'static') order.push('firstPerMonth', 'independent')
        for (const label of order) {
          const sample = rows[label]
          const control = reference(sample)
          const real = sample.models.real
          if (real.hits[2] <= control.hits[2] || real.meanLog <= control.meanLog) failed.push(label)
        }
        const pooledAreaWins = models.real.hits.filter((h, i) => h > reference(t.pooled).hits[i]).length
        const ok = failed.length === 0 && pooledAreaWins >= 4
        assert.deepEqual(t.consistency[key], { failed, pooledAreaWins, pass: ok })
        if (key !== 'summary') consistent &&= ok
      }
      assert.equal(t.consistentWin, consistent)
      assert.deepEqual(t.bootstrap, {
        area: 0.05, blocks: 36 * 72 * 8, degrees: 5, months: 3, seed: 2024, draws: 2000, coverage: 0.95
      })
      for (const key of [...controls, 'shuffleMean']) {
        const d = t.paired[key]
        const control = key === 'shuffleMean'
          ? { hits: shuffle.hits.map(h => h.mean), meanLog: shuffle.meanLog.mean }
          : models[key]
        close(d.hitRateDiff, (models.real.hits[2] - control.hits[2]) / events)
        close(d.logDiff, models.real.meanLog - control.meanLog)
        for (const interval of [d.logInterval, d.hitRateInterval]) {
          vector(interval, 2)
          assert.ok(interval[0] <= interval[1])
        }
      }
    }
  }
})

test('the chosen steps reproduce zero and full forecasts under both assignment schemes', () => {
  assert.equal(score.issue, 2024)
  for (const family of ['original', 'tight']) {
    const chosen = score[family]
    const full = score.full[family]
    const begin = family === 'original' ? 1 : 1000
    const assignments = [
      model.arms[0],
      ...model.arms.slice(begin, begin + model.shuffles),
      ...model.arms.slice(1999)
    ]
    const labels = ['real', ...shuffles, ...stages, ...rotations]
    assert.equal(assignments.length, labels.length)
    for (const task of tasks) {
      const selected = chosen[task].pooled.models
      const unconstrained = full[task].pooled.models
      for (const [i, name] of labels.entries()) {
        const row = assignments[i]
        const step = task === 'static' ? row.mapStep : row.activeStep
        const top = task === 'static' ? 2 : 8
        if (step === 0) same(selected[name], selected.summary)
        if (step === top) same(selected[name], unconstrained[name])
        if (task === 'active') {
          if (step < 3) close(selected[name].meanRingLog, selected.summary.meanRingLog)
          if (step % 3 === 0) close(selected[name].meanWithinRingLog, selected.summary.meanWithinRingLog)
        }
      }
    }
  }
})

test('verify conditional bearing, direction omissions and the joint consistency requirement', () => {
  const { maxRingDifference, changedCaps, replacedTiles } = score.bearing
  assert.ok(maxRingDifference >= 0 && maxRingDifference < 1e-12)
  assert.ok(changedCaps >= 0 && changedCaps <= score.informativeStarts)
  assert.ok(changedCaps <= replacedTiles && replacedTiles <= 5 * changedCaps)
  for (const r of reports) {
    for (const task of tasks) {
      const m = r[task].pooled.models
      for (const item of Object.values(m)) {
        const log = task === 'static'
          ? item.meanRegionLog + item.meanWithinRegionLog
          : item.meanRingLog + item.meanWithinRingLog
        close(log, item.meanLog)
        assert.equal(item.realOnlyHits - item.modelOnlyHits, m.real.hits[2] - item.hits[2])
      }
    }
    const { summary, real, direction, distance, depth, dip } = r.active.pooled.models
    close(direction.meanRingLog, summary.meanRingLog)
    close(distance.meanWithinRingLog, summary.meanWithinRingLog)
    close(real.meanWithinRingLog, direction.meanWithinRingLog)
    close(real.meanRingLog, distance.meanRingLog)
    close(depth.meanWithinRingLog, summary.meanWithinRingLog)
    close(dip.meanWithinRingLog, summary.meanWithinRingLog)
    close(real.meanLog + summary.meanLog, direction.meanLog + distance.meanLog)
    assert.equal(r.consistentWin, r.static.consistentWin && r.active.consistentWin)
  }
  assert.equal(score.consistentWin, score.original.consistentWin && score.tight.consistentWin)
})
