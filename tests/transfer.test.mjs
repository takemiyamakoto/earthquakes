import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'

const dir = 'research/transfer/'
const read = name => readFileSync(new URL('../' + name, import.meta.url))
const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const json = name => JSON.parse(read(name))
const results = name => json(dir + 'results/' + name + '.json')
const design = json(dir + 'design.json')
const model = results('model')
const lock = results('freeze')
const score = results('score')
const shuffled = model.order.slice(4)
const mean = a => a.reduce((x,y) => x + y, 0) / a.length
const median = a => a.toSorted((x,y) => x - y)[Math.floor(a.length / 2)]
const close = (x,y) => assert.ok(Math.abs(x-y) < 1e-9, x + ' vs ' + y)

test('transfer freeze binds forecasts and training and evaluation inputs', () => {
  assert.equal(sha(read(dir + 'results/model.json')), lock.modelSha256)
  assert.equal(sha(read(dir + 'results/maps.bin')), lock.mapsSha256)
  assert.equal(sha(read(dir + 'design.json')), lock.designSha256)
  assert.equal(sha(read('data/catalog.csv')), lock.catalogSha256)
  for (const [file, hash] of Object.entries(lock.sourceSha256))
    assert.equal(sha(read(file)), hash, file)
  for (const file of [dir + 'src/kernel.rs', dir + 'src/sequences.rs', 'research/directional/src/report.rs'])
    assert.ok(file in lock.sourceSha256)
  assert.equal(model.targetsAtIssue, 0)
  assert.equal(model.trainingThrough, design.trainingThrough)
  assert.deepEqual(model.folds.slice(0,-1).map(f => f.issue), design.trainIssues)
  assert.equal(model.folds.at(-1).issue, design.issue)
  for (const f of model.folds) {
    assert.equal(f.historyThrough, f.issue - 1)
    if (f.issue === design.issue) assert.equal(f.events + f.matches + f.starts, 0)
    else assert.ok(f.events > f.starts && f.starts > f.matches && f.matches > 0)
  }
})

test('transfer histograms and pretraining samples end before the test period', () => {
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
    if (f.issue === design.issue) {
      assert.equal(f.small, null)
    } else {
      assert.ok(f.small.staticEvents > 0 && f.small.activeSampled > 0)
      assert.ok(f.small.activeSampled <= f.small.activeMatches)
      assert.equal(f.small.coverageFrom, f.issue - 6)
      assert.equal(f.small.coverageThrough, f.issue - 1)
      assert.ok(f.small.regions > 0 && f.small.cells > 0 && f.small.cells <= model.cells)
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
  assert.ok(referenceSeeds[1] < firstTestSeed)
  assert.equal(model.arms.length, model.order.length)
  const all = [model.arms[0], ...model.arms.slice(4)]
  assert.equal(new Set(all.map(a => a.fingerprint)).size, 1000)
  for (const [i,arm] of all.entries()) {
    assert.match(arm.mapHash, /^[a-f0-9]{64}$/)
    assert.equal(arm.changed.length, model.folds.length)
    assert.ok(arm.supported > 0 && arm.double <= arm.supported)
    for (const [j,n] of arm.changed.entries())
      assert.ok(i === 0 ? n === 0 : n > 0 && n < model.folds[j].eligibleDepths)
    for (const fit of [arm.global,arm.active]) {
      assert.equal(fit.weights.length, 2)
      assert.ok(fit.weights.every(b => b.length === 16 && b.every(Number.isFinite)))
      assert.equal(fit.ringWeights.length, 5)
      assert.ok(fit.ringWeights.every(b => b.length === 4 && b.every(Number.isFinite)))
      assert.equal(fit.factor.length, 7)
      assert.ok(fit.factor.every(v => Number.isFinite(v) && v >= 0 && v <= 1))
      assert.equal(fit.calibration.length, 7)
      assert.ok(fit.calibration.every(b => b.length === 4 && b.every(Number.isFinite) && b[1] >= 0))
    }
  }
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

test('verify all ranks, decomposition, previous forecasts and consistency from individual scores', () => {
  assert.equal(score.informativeStarts,score.active.pooled.events)
  assert.ok(score.eligibleStarts > score.informativeStarts)
  const prior = json('research/conditional/results/score.json')
  for (const key of ['active','static']) {
    const t = score[key]
    const global = key === 'static'
    const {models, events} = t.pooled
    assert.equal(events, t.years[2024].events + t.years[2025].events)
    for(const [now,old] of [['priorHistory','history'],['priorFixed','fixed']]) {
      const baseline = prior[key].pooled.models[old]
      assert.deepEqual(models[now].hits,baseline.hits)
      close(models[now].meanLog,baseline.meanLog)
    }
    const earlier = json('research/directional/results/score.json')[key].pooled.models
    for(const [now,old] of [['directionalHistory','history'],['directionalFixed','fixed']]) {
      assert.deepEqual(models[now].hits,earlier[old].hits)
      close(models[now].meanLog,earlier[old].meanLog)
    }
    for (const item of Object.values(models)) {
      close(item.meanLog,global ? item.meanRegionLog+item.meanWithinRegionLog : item.meanRingLog+item.meanWithinRingLog)
      assert.equal(item.realOnlyHits-item.modelOnlyHits,models.real.hits[2]-item.hits[2])
    }
    for (const sample of [t.pooled,t.years[2024],t.years[2025]]) {
      const controls = shuffled.map(k => sample.models[k])
      const real = sample.models.real
      const metrics = [m=>m.meanLog,...design.areas.map((_,i)=>m=>m.hits[i])]
      const summaries = [sample.shuffle.meanLog,...sample.shuffle.hits]
      for (const [i,metric] of metrics.entries()) {
        const values = controls.map(metric)
        const a = summaries[i]
        assert.equal(a.beaten,values.filter(v=>v<metric(real)).length)
        assert.equal(a.tied,values.filter(v=>v===metric(real)).length)
        assert.equal(a.median,median(values))
        close(a.mean,mean(values))
      }
      assert.equal(sample.shuffle.beatenBoth,controls.filter(c=>real.meanLog>c.meanLog&&real.hits[2]>c.hits[2]).length)
    }
    const samples = [t.pooled,...Object.values(t.years),...t.omitSector,t.regularDepth]
    if (global) samples.push(t.firstPerMonth,t.independent)
    const s = t.pooled.shuffle
    let pass = s.meanLog.beaten >= design.required && s.hits[2].beaten >= design.required
    assert.equal(t.all999,s.beatenBoth===shuffled.length)
    assert.equal(t.shufflePass,pass)
    for (const ref of ['history','fixed','shuffleMedian']) {
      const get = q => q.models[ref] ?? { meanLog:q.shuffle.meanLog.median, hits:q.shuffle.hits.map(h=>h.median) }
      const wins = models.real.hits.filter((v,i)=>v>get(t.pooled).hits[i]).length
      const ok = wins>=4 && samples.every(q=>q.models.real.hits[2]>get(q).hits[2] && q.models.real.meanLog>get(q).meanLog)
      assert.equal(t.consistency[ref].pass,ok)
      pass &&= ok
    }
    assert.equal(t.consistentWin,pass)
    close(t.paired.shuffleMean.logDiff,models.real.meanLog-s.meanLog.mean)
    close(t.paired.shuffleMean.hitRateDiff,(models.real.hits[2]-s.hits[2].mean)/events)
  }
})

test('replicate stability-adjusted calibration and the likelihood guard across all fits', () => {
  const clip = v => Math.max(0, Math.min(1, v))
  const primary = model.arms.filter((_,i)=> i === 0 || i >= 4)
  const fits = [...model.globalBase,...model.activeBase,...primary.flatMap(a=>[a.global,a.active])]
  for (const fit of fits) {
    for(const [j,[g,info,soft,instability]] of fit.calibration.entries()) {
      assert.ok(instability >= 0 && info >= 0)
      const parent = j < 2 ? 0.25 : fit.factor[1]
      const strength = j < 2 ? 4 : 2
      const gain = g - instability + strength*parent
      const curvature = info + strength
      const base = clip(gain/curvature)
      const utility = v => v*(gain-0.5*v*curvature)
      const candidate = w => clip((gain+w*soft)/curvature)
      const w = base === 0 ? 0 : [0.5,0.25,0.125,0].find(v => utility(candidate(v)) >= 0.75*utility(base))
      assert.equal(w,fit.coverageWeight[j])
      close(fit.factor[j],candidate(w))
    }
  }
  for (const arm of primary) {
    const fit = arm.active
    for (const j of [0,1,2]) close(fit.calibration[1][j],fit.calibration.slice(2).reduce((a,b)=>a+b[j],0))
    assert.ok(fit.ringWeights.every(w=>w.some(v=>v!==0)))
    assert.ok(arm.global.ringWeights.flat().every(v=>v===0))
  }
})

test('all controls and shuffles cover identical historical target populations', () => {
  const earlier = json('research/directional/results/model.json')
  for (const [i,f] of model.folds.entries()) {
    for (const key of ['issue','historyThrough','starts','matches','eligibleDepths','events'])
      assert.equal(f[key],earlier.folds[i][key])
  }
  for (const [i,arm] of model.arms.entries()) {
    assert.deepEqual(arm.changed,earlier.arms[i].changed)
    assert.equal(arm.supported,earlier.arms[i].supported)
    assert.equal(arm.double,earlier.arms[i].double)
  }
})
