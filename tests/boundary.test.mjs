import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync } from 'node:fs'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'

const dir = 'research/boundary/'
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

test('boundary freeze binds forecasts and training and evaluation inputs', () => {
  assert.equal(sha(read(dir + 'results/model.json')), lock.modelSha256)
  assert.equal(sha(read(dir + 'results/maps.bin')), lock.mapsSha256)
  assert.equal(sha(read(dir + 'design.json')), lock.designSha256)
  assert.equal(sha(read('data/catalog.csv')), lock.catalogSha256)
  for (const [file, hash] of Object.entries(lock.sourceSha256))
    assert.equal(sha(read(file)), hash, file)
  const sources = readdirSync(new URL('../' + dir + 'src/', import.meta.url)).filter(s => s.endsWith('.rs'))
  const dependencies = ['features', 'hierarchy', 'inputs', 'kernel', 'sequences', 'small']
  for (const file of [
    'scripts/score-boundary.mjs', dir + 'Cargo.toml', dir + 'Cargo.lock',
    ...sources.map(s => dir + 'src/' + s),
    ...dependencies.map(s => 'research/transfer/src/' + s + '.rs'),
    'research/directional/src/report.rs', 'research/partition/results/model.json', dir + 'results/stability.json',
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

test('replay the earlier controls and check the eight expert omissions on both tasks', () => {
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
  for (const report of [score, ...Object.values(score.variants)]) {
    for (const key of ['active','static']) {
      const t = report[key]
      if (!t) continue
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
  }
})

const previous = json('research/partition/results/model.json')
const oldScore = json('research/partition/results/score.json')
const sizes = ['parent', 'local']
const periods = r => [r.pooled, r.years[2024], r.years[2025]]

test('hold all shared forecasts, original slopes and assignment fingerprints fixed at every step', () => {
  assert.deepEqual(model.experts, [...previous.experts, 'cutoff'])
  for (const k of ['order','activeBase','activeHistory','globalBase','mix','referenceLaws','contrastLaws'])
    assert.deepEqual(model[k], previous[k])
  for (const [i, f] of model.folds.entries()) {
    const { clusters, ...rest } = f
    assert.deepEqual(rest, previous.folds[i])
    for (const [j, [months, groups]] of clusters.entries()) {
      if (f.issue === 2024) assert.equal(months + groups, 0)
      else {
        const n = j ? f.matches : f.events
        assert.ok(months > 0 && months <= n && groups > 0 && groups <= n)
      }
    }
  }
  for (const [i, arm] of model.arms.entries()) {
    const old = previous.arms[i]
    for (const k of ['fingerprint', 'changed', 'law', 'contrast', 'reconstruction'])
      assert.deepEqual(arm[k], old[k])
    if (i >= 1 && i <= 3) {
      assert.equal(arm.mapHash, old.mapHash)
      continue
    }
    assert.equal(arm.stageHashes.length, 2)
    assert.equal(arm.stageHashes[0], old.mapHash)
    for (const task of ['global','active']) {
      for (const head of sizes) {
        assert.deepEqual(arm[task][head].weights.slice(0,7), old[task][head].weights)
        assert.deepEqual(arm[task].original[head], [...old[task][head].factor,0])
        assert.equal(arm[task].clustered[head][7],0)
      }
    }
  }
  for (const task of ['static','active']) {
    const before = periods(oldScore[task])
    const original = periods(score.variants.original[task])
    for (const [i, r] of original.entries()) {
      for (const name of model.order) assert.deepEqual(r.models[name], before[i].models[name])
      assert.deepEqual(r.shuffle, before[i].shuffle)
    }
    for (const result of [score, ...Object.values(score.variants)]) {
      if (!result[task]) continue
      for (const [i, r] of periods(result[task]).entries()) {
        assert.equal(r.events, before[i].events)
        for (const k of ['history','fixed','summary']) {
          const old = before[i].models[k]
          assert.deepEqual(r.models[k].hits,old.hits)
          assert.equal(r.models[k].meanLog,old.meanLog)
        }
      }
    }
  }
})

test('cutoff fits use the very same earlier contests in each model and horizontal control', () => {
  const check = (f, i) => {
    assert.equal(f.folds, design.trainIssues.length)
    assert.equal(f.sum.length, 2)
    for (const half of f.sum) finite(half, 16)
    assert.deepEqual(f.pairs, primary[0].cutoff[i].pairs)
    assert.ok(f.pairs.every(n => Number.isSafeInteger(n) && n > 0))
  }
  for (const arm of primary) arm.cutoff.forEach(check)
  check(model.historyCutoff, 1)
  assert.ok(primary[0].cutoff.every(f => f.sum.flat().some(Boolean)))
})

function choose(trials, active, rule, eligibility = false) {
  assert.equal(trials.length,25)
  const valid = (t,n) => t.logGain > 1e-10 && t.weightedGain >= 0 && t.positiveWindows >= n
  const coverage = t => rule === 'original' ? t.coverage : t.stableCoverage
  let best = 0
  for (const [i,t] of trials.entries()) {
    const l = i % 5, p = i-l
    close(t.logGain, trials[p].logGain + trials[l].logGain)
    close(t.weightedGain, trials[p].weightedGain + trials[l].weightedGain)
    const hits = rule === 'original' ? t.hitChange[2] >= 0 :
      t.month + 1e-10 >= t.peakMonth && t.block + 1e-10 >= t.peakBlock
    const ok = i === 0 || (
      (!p || rule !== 'bearing' && valid(trials[p], active ? 2 : 3)) &&
      (!l || rule !== 'distance' && valid(trials[l], 2)) &&
      valid(t,2) && hits && coverage(t) >= 0
    )
    if (eligibility) assert.equal(t.eligible,ok)
    if (ok && (coverage(t) > coverage(trials[best]) ||
        coverage(t) === coverage(trials[best]) && t.logGain > trials[best].logGain)) best = i
  }
  return best
}

test('reconstruct cluster, cutoff, distance and bearing choices without using the replay', () => {
  const check = (m, active, prior) => {
    for (const rule of ['joint', 'bearing', 'distance']) {
      const best = choose(m.trials,active,rule,rule === (active ? 'bearing' : 'joint'))
      assert.equal(m[rule].index,best)
      for (const [j,head] of sizes.entries()) {
        const step = j ? best % 5 : Math.floor(best / 5)
        const h = m[head]
        finite(h.blend, 8)
        assert.ok(h.blend.every(x => x >= 0) && h.blend.reduce((a,b) => a+b) <= 1 + 1e-10)
        for (const [i,b] of h.blend.entries()) close(m[rule][head][i], b * step / 4)
      }
    }
    const primary = active ? m.bearing : m.joint
    for (const head of sizes) assert.deepEqual(primary[head],m[head].factor)
    assert.equal(primary.index, 5*m.parent.selected + m.local.selected)
    if (m.earlierTrials) {
      assert.equal(choose(m.earlierTrials,active,'original'),m.original.index)
      assert.equal(choose(m.earlierTrials,active,'clustered',true),m.clustered.index)
    }
    if (prior) assert.equal(m.original.index, 5*prior.parent.selected + prior.local.selected)
  }
  for (const [i, arm] of model.arms.entries()) {
    if (i >= 1 && i <= 3) continue
    check(arm.global,false,previous.arms[i].global)
    check(arm.active,true,previous.arms[i].active)
  }
  check(model.bearingHistory,true)
})

test('raw and grouped hit changes reconcile over the four earlier windows including single deletions', () => {
  const real = model.arms[0]
  const held = model.folds.filter(f => design.calibrationIssues.includes(f.issue))
  for (const [m,task] of [[real.global,0],[real.active,1],[model.bearingHistory,1]]) {
    for (const t of [...m.trials, ...m.earlierTrials]) {
      assert.equal(t.windows.length, held.length)
      let month=0, block=0, peakMonth=0, peakBlock=0, changed=0, utility=0, rawUtility=0
      const raw=[0,0,0,0,0]
      let total=0
      for (const [i,[gain, metrics]] of t.windows.entries()) {
        total += gain
        const f=held[i]
        const [nm,nb]=f.clusters[task]
        const scale=n=>Math.max(1,0.1*Math.sqrt(n))
        for (const [k,v] of metrics.entries()) {
          raw[k]+=v.raw
          utility+=(Math.tanh(v.month/scale(nm))+Math.tanh(v.block/scale(nb)))/10
          rawUtility+=Math.tanh(v.raw/scale(task ? f.matches : f.events))/5
          assert.ok(v.changed <= nb)
        }
        const v=metrics[2]
        month+=v.month
        block+=v.block
        peakMonth=Math.max(peakMonth,v.month-v.worstMonth)
        peakBlock=Math.max(peakBlock,v.block-v.worstBlock)
        changed+=v.changed
      }
      close(total,t.logGain)
      close(rawUtility,t.coverage)
      close(utility,t.stableCoverage)
      assert.deepEqual(raw,t.hitChange)
      assert.ok(peakMonth<=1+1e-10 && peakBlock<=1+1e-10)
      for (const [k,v] of Object.entries({month,block,peakMonth,peakBlock,changed})) close(t[k],v)
    }
  }
})

test('only pre-2024 windows enter calibration stability and the latest fit reproduces both choices', () => {
  const windows=results('stability')
  assert.deepEqual(windows.map(r => r.first),[2010,2012,2014,2016])
  for (const w of windows) {
    assert.equal(w.through,w.first+7)
    for (const t of ['static','active']) {
      const m=w[t]
      assert.equal(m.following === null,w.through === 2023)
      if (m.following) {
        assert.equal(m.following.windows.length,1)
        if (m.selected === 0) {
          assert.equal(m.following.logGain,0)
          assert.equal(m.following.hitChange[2],0)
        }
      } else {
        const fit=primary[0][t === 'static' ? 'global' : 'active']
        const {windows: held,...trial}=fit.trials[m.selected]
        assert.equal(held.length,4)
        assert.deepEqual(m.training,trial)
        assert.deepEqual(m.parent,fit.parent.factor)
        assert.deepEqual(m.local,fit.local.factor)
      }
    }
  }
})

test('direction is measured against identical ring masses and distance-only keeps conditional bearing', () => {
  const { summary }=score.active.pooled.models
  for (const key of ['real',...shuffled]) {
    for (const [k,t] of [['selected',score.active],['half',score.variants.halfBearing.active]]) {
      const d=score.bearing[key][k]
      assert.ok(d.maxRingDifference>=0 && d.maxRingDifference<1e-12)
      assert.ok(d.changedCaps<=score.informativeStarts && d.changedCaps<=d.replacedTiles)
      assert.ok(d.replacedTiles<=5*d.changedCaps)
      const m=t.pooled.models[key]
      close(m.meanRingLog,summary.meanRingLog)
      assert.ok(Math.abs(m.hits[2]-summary.hits[2])<=d.changedCaps)
    }
    close(score.variants.distance.active.pooled.models[key].meanWithinRingLog,summary.meanWithinRingLog)
  }
  for (const key of ['bearingHistory','halfHistory']) {
    const m=score.horizontal[key]
    assert.ok(score.bearing[key].maxRingDifference<1e-12)
    assert.equal(m.hits,m.years['2024']+m.years['2025'])
    close(m.meanRingLog,summary.meanRingLog)
    close(m.meanLog,m.meanRingLog+m.meanWithinRingLog)
  }
})
