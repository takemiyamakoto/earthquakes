import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync } from 'node:fs'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'

const dir = 'research/partition/'
const read = name => readFileSync(new URL('../' + name, import.meta.url))
const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const json = name => JSON.parse(read(name))
const results = name => json(dir + 'results/' + name + '.json')
const design = json(dir + 'design.json')
const model = results('model')
const lock = results('freeze')
const score = results('score')
const shuffled = model.order.slice(4)
const primary = [model.arms[0], ...model.arms.slice(4)]
const fractions = [0, 0.01, 0.025, 0.05, 0.1]
const mean = a => a.reduce((x,y) => x + y, 0) / a.length
const median = a => a.toSorted((x,y) => x - y)[Math.floor(a.length / 2)]
const close = (x,y) => assert.ok(Math.abs(x-y) < 1e-9, x + ' vs ' + y)
const finite = (a, length) => {
  assert.equal(a.length, length)
  assert.ok(a.every(Number.isFinite))
}

test('partition freeze binds forecasts and training and evaluation inputs', () => {
  assert.equal(sha(read(dir + 'results/model.json')), lock.modelSha256)
  assert.equal(sha(read(dir + 'results/maps.bin')), lock.mapsSha256)
  assert.equal(sha(read(dir + 'design.json')), lock.designSha256)
  assert.equal(sha(read('data/catalog.csv')), lock.catalogSha256)
  for (const [file, hash] of Object.entries(lock.sourceSha256))
    assert.equal(sha(read(file)), hash, file)
  const sources = readdirSync(new URL('../' + dir + 'src/', import.meta.url)).filter(s => s.endsWith('.rs'))
  const dependencies = ['features', 'hierarchy', 'inputs', 'kernel', 'sequences', 'small']
  for (const file of [
    'scripts/score-partition.mjs', dir + 'Cargo.toml', dir + 'Cargo.lock',
    ...sources.map(s => dir + 'src/' + s),
    ...dependencies.map(s => 'research/transfer/src/' + s + '.rs'),
    'research/directional/src/report.rs',
    ...['conditional','directional','transfer','robust'].flatMap(study =>
      ['model.json','maps.bin'].map(file => 'research/' + study + '/results/' + file))
  ]) assert.ok(file in lock.sourceSha256, file)
  assert.equal(model.issue, 2024)
  assert.equal(model.targetsAtIssue, 0)
  assert.equal(model.trainingThrough, model.issue - 1)
  assert.equal(model.trainingThrough, design.trainingThrough)
  assert.deepEqual(model.folds.slice(0,-1).map(f => f.issue), design.trainIssues)
  assert.equal(model.folds.at(-1).issue, design.issue)
  for (const f of model.folds) {
    assert.equal(f.historyThrough, f.issue - 1)
    assert.ok(fractions.includes(f.priorFraction))
    if (f.issue <= design.calibrationIssues[0]) assert.equal(f.priorFraction, 0)
    if (f.issue === design.issue) {
      assert.equal(f.events + f.matches + f.starts, 0)
      assert.equal(f.small, null)
      assert.equal(f.balancedMass, undefined)
      assert.equal(f.priorFraction, model.mixFraction)
    } else {
      assert.ok(f.events > f.starts && f.starts > f.matches && f.matches > 0)
      assert.ok(Math.abs(f.balancedMass - f.events) < 1e-6)
      assert.equal(f.small.coverageThrough, f.historyThrough)
      assert.equal(f.small.coverageFrom, f.issue - 6)
      assert.equal(f.small.activeSampled, Math.min(200, f.small.activeMatches))
    }
  }
})

test('displacement samples and quiet-source histograms precede each forecast', () => {
  let previous = 0
  for (const f of model.folds) {
    const k = f.kernel
    assert.equal(k.historyThrough, f.issue - 1)
    assert.deepEqual(k.lagDays, [1, 7, 30])
    assert.equal(k.starts.length, k.magnitudeCuts.length + 1)
    const count = k.starts.reduce((a,b) => a+b)
    assert.ok(count > previous)
    previous = count
    let expected = 0
    for (const [i,n] of k.starts.entries()) {
      const first = k.first[i].flat().reduce((a,b) => a+b)
      assert.ok(first <= n && k.firstPerStart[i] >= 0 && k.firstPerStart[i] <= 1)
      assert.ok(k.laterPerStart[i] >= 0)
      expected += n * (k.firstPerStart[i] + k.laterPerStart[i])
    }
    close(k.expectedArrivals, expected)
    assert.ok(k.expectedRapid > 0 && k.expectedRapid < k.expectedArrivals)
    const d = f.displacement
    assert.equal(d.historyThrough, f.issue - 1)
    assert.equal(d.quiet, count)
    assert.equal(d.sampled, Math.min(6144, count))
    assert.equal(f.staticSources, d.sampled)
    assert.equal(d.subtiles, 400)
    assert.ok(d.weightedArrivals > 0)
    assert.ok(Number.isSafeInteger(d.dependent) && d.dependent > 0)
    close(d.clusterShare, d.dependent / (count + d.dependent))
    finite(d.population, 30)
    finite(d.allocation, 30)
    assert.equal(d.population.reduce((a,b) => a+b), count)
    assert.equal(d.allocation.reduce((a,b) => a+b), d.sampled)
    // Reserve one sample for every occupied longitude × magnitude
    // stratum. Check the integer allocation of all remaining samples.
    const occupied = d.population.filter(n => n > 0).length
    const quota = n => Math.floor(n * (d.sampled - occupied) / Math.max(1, count - occupied))
    let residual = 0
    for (const [i, n] of d.population.entries()) {
      assert.ok(Number.isSafeInteger(n) && n >= 0)
      const first = Number(n > 0)
      const more = n - first
      assert.equal(d.allocation[i], first + quota(residual + more) - quota(residual))
      residual += more
    }
    for (const [i, total] of k.starts.entries())
      assert.equal(d.population.filter((_,j) => j % 5 === i).reduce((a,b) => a+b), total)
    assert.deepEqual(d.magnitudeCuts, k.magnitudeCuts)
    assert.ok(d.backgroundGeometricMean >= 1)
    for (const v of [d.association, d.radialScale, d.arrivalRate]) finite(v, k.starts.length)
    for (const [i, a] of d.association.entries()) {
      assert.ok(a >= 0.05 && a <= 0.95)
      const scale = d.radialScale[i]
      const inner = 0.04 * (1 + scale) / (0.04 + scale)
      assert.ok(scale > 0 && inner >= 0.055 - 1e-9 && inner <= 0.96 + 1e-9)
      close(d.arrivalRate[i], 0.25 * (k.firstPerStart[i] + k.laterPerStart[i]) + 0.75 * expected / count)
    }
  }
})

test('accept a common source mixture only when every baseline retains both scores', () => {
  const { gain, hitChange, windows } = model.mix
  assert.equal(windows, design.calibrationIssues.length)
  assert.equal(gain.length, fractions.length)
  assert.equal(hitChange.length, fractions.length)
  assert.deepEqual(gain[0], [0,0,0])
  assert.deepEqual(hitChange[0], [0,0,0])
  let best = 0
  for (let i = 0; i < fractions.length; i++) {
    finite(gain[i], 3)
    finite(hitChange[i], 3)
    assert.ok(hitChange[i].every(Number.isSafeInteger))
    if (gain[i].every(v => v >= 0) && hitChange[i].every(v => v >= 0) &&
        gain[i][2] > gain[best][2]) best = i
  }
  assert.equal(model.mixFraction, fractions[best])
})

test('all geometry assignments learn the displacement law on the same earlier matches', () => {
  const count = model.folds.slice(0,-1).reduce((n, f) => n + f.matches, 0)
  assert.equal(model.referenceLaws.length, model.referenceSeeds.length)
  assert.equal(model.contrastLaws.length, model.contrastSeeds.length)
  assert.equal(model.displacement.length, 4)
  for (const law of [...model.referenceLaws, ...model.contrastLaws, ...primary.map(arm => arm.law)]) {
    assert.equal(law.count, count)
    assert.ok(law.associated_mass > 0 && law.associated_mass <= count)
    close(law.associated_mass, primary[0].law.associated_mass)
    finite(law.gain, 5)
    finite(law.information, 5)
    assert.ok(law.information.every(x => x >= 0))
  }
})

test('permutation references are separate and every scored arm has a frozen forecast', () => {
  const { firstTestSeed, lastTestSeed, referenceSeeds, shuffles } = design.controls
  assert.equal(shuffles, 999)
  assert.equal(shuffled.length, shuffles)
  assert.equal(model.firstSeed, firstTestSeed)
  assert.equal(model.firstSeed + shuffles - 1, lastTestSeed)
  assert.deepEqual(model.referenceSeeds, Array.from({length:12}, (_,i) => referenceSeeds[0]+i))
  assert.deepEqual(model.contrastSeeds, [710001, 710002, 710003, 710004])
  assert.ok(referenceSeeds[1] < model.contrastSeeds[0] && model.contrastSeeds.at(-1) < firstTestSeed)
  assert.equal(model.arms.length, model.order.length)
  assert.equal(new Set(primary.map(a => a.fingerprint)).size, 1000)
  for (const [i,arm] of primary.entries()) {
    assert.match(arm.mapHash, /^[a-f0-9]{64}$/)
    assert.equal(arm.contrast.length, 2)
    for (const learner of arm.contrast) {
      assert.equal(learner.folds, design.trainIssues.length)
      assert.equal(learner.sum.length, 2)
      for (const half of learner.sum) finite(half, 16)
    }
    assert.equal(arm.changed.length, model.folds.length)
    assert.ok(arm.supported > 0 && arm.double <= arm.supported && arm.supported <= model.cells)
    assert.ok(arm.extended > 0 && arm.extended < arm.oriented && arm.oriented <= model.cells)
    const t = arm.reconstruction
    assert.ok(t.patches >= 32 && t.held >= 2 * t.patches)
    assert.ok(Number.isFinite(t.mae_km) && t.mae_km >= 0 && t.mae_km <= 700)
    assert.ok(Number.isFinite(t.mean_skill) && t.mean_skill >= 0 && t.mean_skill <= 1)
    for (const [j,n] of arm.changed.entries())
      assert.ok(i === 0 ? n === 0 : n > 0 && n < model.folds[j].eligibleDepths)
  }
  assert.deepEqual(model.arms[0].reconstruction, model.arms[3].reconstruction)
  assert.equal(model.arms[0].fingerprint, model.arms[3].fingerprint)
  assert.equal(model.arms[1].fingerprint, model.arms[2].fingerprint)
})

test('recompute every static primary forecast from its saved bytes', () => {
  const grid = new Cells(240)
  assert.equal(grid.n, model.cells)
  const maps = read(dir + 'results/maps.bin')
  const width = 4 * grid.n
  assert.equal(maps.length, 4*width)
  const events = read('data/catalog.csv').toString().trim().split('\n')
    .map(row => row.split(',',4)).filter(v => /^202[45]-/.test(v[1]))
    .map(v => grid.index(+v[2],+v[3]))
  assert.equal(events.length, score.static.pooled.events)
  for (const [i,name] of model.order.slice(0,4).entries()) {
    const bytes = maps.subarray(i*width,(i+1)*width)
    assert.equal(sha(bytes),model.arms[i].mapHash)
    const p = Array.from({length:grid.n},(_,j)=>bytes.readFloatLE(j*4))
    assert.ok(p.every(v => v > 0 && Number.isFinite(v)))
    assert.ok(Math.abs(p.reduce((a,b)=>a+b,0)-1) < 1e-6)
    const indices = p.map((_,j)=>j).sort((a,b)=>p[b]-p[a]||a-b)
    const ranks = []
    indices.forEach((j,k)=>{ ranks[j] = k+1 })
    const row = score.static.pooled.models[name]
    assert.deepEqual(row.hits, design.areas.map(a =>
      events.filter(j => ranks[j] <= Math.ceil(a*grid.n)).length))
    close(row.meanLog,mean(events.map(j=>Math.log(p[j]))))
  }
})

test('replay the earlier controls and check the seven expert omissions on both tasks', () => {
  assert.equal(score.informativeStarts, score.active.pooled.events)
  assert.ok(score.eligibleStarts > score.informativeStarts)
  close(score.coverage, score.informativeStarts / score.eligibleStarts)
  for (const [study, prefix] of [['conditional','prior'], ['directional','directional'], ['transfer','transfer']]) {
    const previous = json('research/' + study + '/results/score.json')
    for (const key of ['active','static']) {
      const { models, events } = score[key].pooled
      assert.equal(events, previous[key].pooled.events)
      for (const arm of ['History','Fixed']) {
        const baseline = previous[key].pooled.models[arm.toLowerCase()]
        assert.deepEqual(models[prefix + arm].hits, baseline.hits)
        close(models[prefix + arm].meanLog, baseline.meanLog)
      }
      if (study === 'transfer' && key === 'active') {
        for (const name of ['history', 'fixed', 'summary']) {
          const baseline = previous.active.pooled.models[name]
          assert.deepEqual(models[name].hits, baseline.hits)
          close(models[name].meanLog, baseline.meanLog)
        }
      }
    }
  }
  for (const [key, fit] of [['active', primary[0].active], ['static', primary[0].global]]) {
    const { models } = score[key].pooled
    if (key === 'active' || model.mixFraction === 0) {
      for (const name of ['History', 'Fixed', 'Summary'])
        assert.deepEqual(models['bare' + name], models[name.toLowerCase()])
    }
    for (const [j, name] of model.experts.entries()) {
      const removed = models['without-' + name]
      assert.ok(removed)
      const heads = [fit.parent, fit.local]
      if (heads.every(h => h.factor[j] === 0)) assert.deepEqual(removed, models.real)
      if (heads.every(h => h.factor.every((v, i) => i === j || v === 0)))
        assert.deepEqual(removed, models.summary)
    }
  }
})

test('each conditional correction preserves the other part of the location score', () => {
  for (const [task, parent, local] of [
    ['static', 'meanRegionLog', 'meanWithinRegionLog'],
    ['active', 'meanRingLog', 'meanWithinRingLog'],
  ]) {
    const { parentOnly, localOnly, real, summary } = score[task].pooled.models
    // Static scores use serialized float32 probabilities, so the
    // separately rounded products agree only up to map precision.
    const tolerance = task === 'static' ? 1e-6 : 1e-9
    const near = (a,b) => assert.ok(Math.abs(a-b) < tolerance, a + ' vs ' + b)
    near(parentOnly[parent], real[parent])
    near(parentOnly[local], summary[local])
    near(localOnly[local], real[local])
    near(localOnly[parent], summary[parent])
    near(parentOnly.meanLog + localOnly.meanLog, real.meanLog + summary.meanLog)
  }
})

test('reconstruct shuffle ranks, strict wins and robustness decisions from individual scores', () => {
  for (const key of ['active','static']) {
    const t = score[key]
    const global = key === 'static'
    const { models, events } = t.pooled
    assert.deepEqual(t.areas, design.areas)
    assert.deepEqual(t.selected, design.areas.map(a => Math.ceil(a * (global ? model.cells : 100))))
    assert.equal(t.areas[2], design.primaryArea)
    assert.equal(t.bootstrap.seed, design.bootstrap.seed)
    assert.equal(t.bootstrap.draws, design.bootstrap.draws)
    assert.equal(t.bootstrap.coverage, design.bootstrap.confidence)
    const [a,b] = [t.years[2024], t.years[2025]]
    assert.equal(events, a.events + b.events)
    for (const [name,item] of Object.entries(models)) {
      close(item.meanLog, global ? item.meanRegionLog + item.meanWithinRegionLog : item.meanRingLog + item.meanWithinRingLog)
      assert.equal(item.realOnlyHits - item.modelOnlyHits, models.real.hits[2] - item.hits[2])
      close(item.meanLog, (a.models[name].meanLog * a.events + b.models[name].meanLog * b.events) / events)
      assert.deepEqual(item.hits, a.models[name].hits.map((n,j) => n + b.models[name].hits[j]))
    }
    for (const sample of [t.pooled, a, b]) {
      const controls = shuffled.map(k => sample.models[k])
      const real = sample.models.real
      const metrics = [m => m.meanLog, ...design.areas.map((_,i) => m => m.hits[i])]
      const summaries = [sample.shuffle.meanLog, ...sample.shuffle.hits]
      assert.equal(sample.shuffle.count, shuffled.length)
      for (const [i,metric] of metrics.entries()) {
        const values = controls.map(metric)
        const stats = summaries[i]
        assert.equal(stats.beaten, values.filter(v => v < metric(real)).length)
        assert.equal(stats.tied, values.filter(v => v === metric(real)).length)
        close(stats.p, (values.length + 1 - stats.beaten) / (values.length + 1))
        assert.equal(stats.median, median(values))
        assert.equal(stats.min, Math.min(...values))
        assert.equal(stats.max, Math.max(...values))
        close(stats.mean, mean(values))
      }
      const both = real.hits.map((v,j) => controls.filter(c => real.meanLog > c.meanLog && v > c.hits[j]).length)
      assert.deepEqual(sample.shuffle.beatenBothByArea, both)
      assert.equal(sample.shuffle.beatenBoth, both[2])
      assert.equal(sample.shuffle.all999, both[2] === shuffled.length)
    }
    assert.equal(t.omitSector.length, 6)
    assert.equal(t.omitSector.reduce((n,q) => n + q.events, 0), 5 * events)
    const samples = [['pooled', t.pooled], ...Object.entries(t.years),
      ...t.omitSector.map((q,i) => ['omitSector' + i,q]), ['regularDepth',t.regularDepth]]
    if (global) samples.push(['firstPerMonth',t.firstPerMonth], ['independent',t.independent])
    const s = t.pooled.shuffle
    let pass = s.meanLog.beaten >= design.required && s.hits[2].beaten >= design.required
    assert.equal(t.all999, s.beatenBoth === shuffled.length)
    assert.equal(t.shufflePass, pass)
    for (const ref of ['history','fixed','summary','shuffleMedian']) {
      const get = q => ref === 'shuffleMedian'
        ? { meanLog:q.shuffle.meanLog.median, hits:q.shuffle.hits.map(h => h.median) }
        : q.models[ref]
      const pooledAreaWins = models.real.hits.filter((v,i) => v > get(t.pooled).hits[i]).length
      const failed = samples.filter(([,q]) => q.models.real.hits[2] <= get(q).hits[2] ||
        q.models.real.meanLog <= get(q).meanLog).map(([label]) => label)
      const ok = pooledAreaWins >= 4 && failed.length === 0
      assert.deepEqual(t.consistency[ref], { pooledAreaWins, failed, pass:ok })
      if (ref !== 'summary') pass &&= ok
    }
    assert.equal(t.consistentWin, pass)
    for (const ref of ['history','fixed','summary','shuffleMean']) {
      const diff = t.paired[ref]
      const baseline = ref === 'shuffleMean' ? { meanLog:s.meanLog.mean, hits:s.hits.map(h => h.mean) } : models[ref]
      close(diff.logDiff, models.real.meanLog - baseline.meanLog)
      close(diff.hitRateDiff, (models.real.hits[2] - baseline.hits[2]) / events)
      for (const pair of [diff.logInterval, diff.hitRateInterval]) {
        finite(pair, 2)
        assert.ok(pair[0] <= pair[1])
      }
    }
  }
})

test('recompute both geometry multipliers from all 25 held-forward trials per task and assignment', () => {
  assert.deepEqual(model.experts,
    ['curvature', 'connectivity', 'scales', 'uncertainty', 'displacement', 'reliability', 'contrast'])
  assert.deepEqual(design.calibrationIssues, [2016, 2018, 2020, 2022])
  const n = model.experts.length
  const verifyHead = h => {
    assert.equal(h.weights.length, n)
    for (const w of h.weights) finite(w, 16)
    for (const v of [h.gradient, h.information, h.heterogeneity, h.blend, h.factor]) finite(v, n)
    assert.ok(h.information.every(v => v >= 0))
    assert.ok(h.heterogeneity.every(v => v >= 0))
    assert.ok(h.blend.every(v => v >= 0 && v <= 1))
    assert.ok(h.blend.reduce((a,b) => a+b, 0) <= 1 + 1e-12)
    assert.ok(Number.isInteger(h.selected) && h.selected >= 0 && h.selected <= 4)
    for (const [j, v] of h.factor.entries()) close(v, h.blend[j] * h.selected / 4)
  }
  const valid = (v, minimum) => v.logGain > 1e-10 && v.weightedGain >= 0 && v.positiveWindows >= minimum
  function verify({ parent, local, trials }, active) {
    verifyHead(parent)
    verifyHead(local)
    assert.equal(trials.length, 25)
    assert.equal(trials[0].coverage, 0)
    assert.equal(trials[0].logGain, 0)
    assert.equal(trials[0].weightedGain, 0)
    assert.deepEqual(trials[0].hitChange, [0,0,0,0,0])
    let best = 0
    for (const [i, t] of trials.entries()) {
      const l = i % 5, p = i - l
      finite(t.hitChange, 5)
      assert.ok(t.hitChange.every(Number.isSafeInteger))
      assert.ok(Number.isFinite(t.coverage) && Number.isInteger(t.positiveWindows))
      assert.ok(t.positiveWindows >= 0 && t.positiveWindows <= design.calibrationIssues.length)
      close(t.logGain, trials[p].logGain + trials[l].logGain)
      close(t.weightedGain, trials[p].weightedGain + trials[l].weightedGain)
      const eligible = i === 0 || (
        (p === 0 || valid(trials[p], active ? 2 : 3)) &&
        (l === 0 || valid(trials[l], 2)) && valid(t, 2) && t.hitChange[2] >= 0 && t.coverage >= 0
      )
      assert.equal(t.eligible, eligible)
      if (eligible && (t.coverage > trials[best].coverage ||
          (t.coverage === trials[best].coverage && t.logGain > trials[best].logGain))) best = i
    }
    assert.equal(5 * parent.selected + local.selected, best)
  }
  for (const arm of primary) {
    verify(arm.global, false)
    verify(arm.active, true)
  }
})

test('retain Transfer target populations and its active base while changing the map training', () => {
  const earlier = json('research/transfer/results/model.json')
  assert.deepEqual(model.order, earlier.order)
  assert.deepEqual(model.activeHistory, earlier.activeHistory)
  assert.deepEqual(model.activeBase, earlier.activeBase)
  assert.equal(model.globalBase.length, 3)
  assert.equal(model.activeBase.length, 3)
  for (const base of [...model.globalBase, ...model.activeBase]) {
    assert.equal(base.weights.length, 2)
    for (const row of base.weights) finite(row, 16)
    assert.equal(base.ringWeights.length, 5)
    for (const row of base.ringWeights) finite(row, 4)
    finite(base.factor, 7)
    assert.ok(base.factor.every(v => v >= 0 && v <= 1))
    finite(base.coverageWeight, 7)
    assert.equal(base.calibration.length, 7)
    for (const row of base.calibration) finite(row, 4)
  }
  for (const [i,f] of model.folds.entries()) {
    for (const key of ['issue','historyThrough','starts','matches','eligibleDepths','events','kernel','small'])
      assert.deepEqual(f[key], earlier.folds[i][key])
  }
  // Stable insertions keep each depth stratum intact but change assignments.
  // Only the real geometry and unshuffled controls retain prior change counts.
  for (const [i, arm] of model.arms.slice(0,4).entries())
    assert.deepEqual(arm.changed, earlier.arms[i].changed)
  assert.ok(model.arms.slice(4).some((a,i) =>
    a.changed.some((v,j) => v !== earlier.arms[i+4].changed[j])))
})

test('secondary comparisons keep paired scores and give each sequence block one vote', () => {
  const s = score.sensitivity
  assert.deepEqual(s.columns, ['hitRate', 'meanLog'])
  for (const key of ['static','active']) {
    const n = score[key].pooled.events
    const blocks = key === 'static' ? s.equalRegionMonths : s.equalSequenceBlocks
    assert.equal(blocks.observations, n)
    assert.ok(blocks.mass > 0 && blocks.mass <= n)
    close(blocks.mass, Math.round(blocks.mass))
    const { high, low } = s[key + 'Pinned']
    assert.ok(high.observations + low.observations <= n)
    assert.equal(high.mass, high.observations)
    assert.equal(low.mass, low.observations)
    for (const row of [high, low, blocks, s.isolatedSequences]) {
      assert.ok(row.observations > 0)
      for (const name of ['real','history','fixed','summary','shuffleMedian']) {
        const [hit, log] = row[name]
        assert.ok(hit >= 0 && hit <= 1 && Number.isFinite(log) && log < 0)
      }
      for (const [i,wins] of row.shuffleWins.entries()) {
        assert.ok(Number.isSafeInteger(wins) && wins >= 0 && wins <= 999)
        assert.equal(wins >= 500, row.real[i] > row.shuffleMedian[i])
      }
    }
  }
  const groups = Math.round(s.equalSequenceBlocks.mass)
  assert.ok(s.isolatedSequences.mass <= groups)
  assert.ok(2*groups - s.isolatedSequences.mass <= s.equalSequenceBlocks.observations)
})
