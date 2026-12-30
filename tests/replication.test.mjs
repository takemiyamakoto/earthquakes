import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync } from 'node:fs'
import test from 'node:test'
import { Cells } from '../src/outlook.ts'

const read = name => readFileSync(new URL('../' + name, import.meta.url))
const sha = b => createHash('sha256').update(b).digest('hex')
const study = 'research/replication/'
const result = name => JSON.parse(read(study + 'results/' + name + '.json'))
const lock = result('freeze')
const model = result('model')
const score = result('score')
const old = JSON.parse(read('research/boundary/results/score.json'))
const close = (a,b) => assert.ok(Math.abs(a-b) < 1e-9, a + ' vs ' + b)
const sum = a => a.reduce((x,y) => x+y, 0)
const series = (n, label, width) => Array.from({ length: n }, (_, i) => label + String(i + 1).padStart(width, '0'))
const ids = series(999, 'shuffle', 3)
const controls = ['history','fixed','summary']
const tasks = ['static','active']
const areas = [0.02,0.04,0.05,0.06,0.10]
const reports = [score.original,score.tight,score.full.original,score.full.tight]

test('check the through-2023 training split, matched priors, freeze and every source digest', () => {
  for (const [file,digest] of Object.entries(lock.sourceSha256)) assert.equal(sha(read(file)), digest, file)
  for (const file of readdirSync(new URL('../' + study + 'src/', import.meta.url),{recursive:true})) {
    if (file.endsWith('.rs')) assert.ok(lock.sourceSha256[study + 'src/' + file])
  }
  for (const file of [study+'src/priors/competition.rs',study+'src/train/inner.rs',study+'src/active/angular.rs','scripts/lock-replication.mjs',
    'research/partition/src/sensitivity.rs','research/patches/src/regress.rs',study + 'Cargo.lock'])
    assert.ok(lock.sourceSha256[file],file)
  for (const [file,key] of [['results/maps.bin','maps'],['results/model.json','model'],['design.json','design']])
    assert.equal(sha(read(study + file)),lock[key + 'Sha256'])
  assert.equal(sha(read('data/catalog.csv')),lock.catalogSha256)
  const earlier = JSON.parse(read('research/reliability/results/model.json'))
  assert.deepEqual(model.folds.map(({eligible,overlapGroups,...fold})=>fold), earlier.folds)
  assert.ok(model.folds.every(f=>f.eligible>f.cases && f.cases>=f.overlapGroups && f.overlapGroups>0))
  assert.ok(model.competition.eligible>model.competition.matched)
  assert.equal(model.competition.issue,2024)
  assert.equal(model.competition.firstTrainingYear,1991)
  assert.ok(model.competition.coefficients.every(a=>a.length===7 && a.every(Number.isFinite)))
  assert.equal(model.inner.size,16)
  assert.ok(model.inner.seed+model.inner.size<=model.firstSeed)
  assert.equal(new Set(model.inner.references.flatMap(r=>r.sha256)).size,10)
  assert.equal(model.issue,2024)
  assert.equal(model.trainingThrough,2023)
  assert.equal(model.folds.length,20)
  const design = JSON.parse(read(study + 'design.json'))
  assert.deepEqual(model.inner.references.map(r=>r.year),design.annual.gate)
  assert.equal(model.arms[0].walk.length,20)
  for (const [j,f] of model.folds.entries()) {
    assert.equal(f.year, 2004+j)
    assert.equal(f.historyThrough, f.year-1)
    assert.equal(f.priorThrough, f.year-1-f.year%2)
    assert.ok(design.annual[f.role].includes(f.year))
    const w = model.arms[0].walk[j]
    assert.equal(w.year,f.year)
    if (f.year<=2014) assert.equal(w.annual.activeStep + w.annual.mapStep,0)
    if (!w.annual.eligible) assert.equal(w.annual.mapStep,0)
    if (!w.annual.mapStep) assert.deepEqual(w.annual.static,w.static)
    if (!w.annual.activeStep) assert.deepEqual(w.annual.active,w.active)
  }
})

const pass = s => s.years>=2 && 2*s.wins>s.years && s.log>1e-10 && s.strata.every(x=>x>1e-10)
function choose(rows) {
  let best = 0
  for (const [i,t] of rows.entries()) {
    assert.equal(t.years,5)
    assert.equal(t.strata.length,2)
    if (pass(t) && t.hits>=0 && (t.hits>rows[best].hits ||
      t.hits===rows[best].hits && t.log>rows[best].log+1e-10)) best = i
  }
  return best
}
test('reconstruct both selectors and verify the shared distance fit is identical in all 2019 arms', () => {
  const names = ['real',...ids,...series(999,'tight',3),'quadrant',...series(19,'rotation',2)]
  assert.deepEqual(model.arms.map(a=>a.name),names)
  const common = model.arms[0].fit.active
  const summary = sha(read(study+'results/maps.bin').subarray(12*model.cells))
  for (const arm of model.arms) {
    const { map, active, map_cal, active_cal } = arm.fit
    assert.equal(map.years,10)
    assert.equal(arm.released, pass(map.combined) && map.pool.years >= 2)
    assert.equal(arm.eligible, pass(map.combined))
    assert.ok(map.transfers>0 && map.contests>map.empty_contests && map.empty_contests>0)
    assert.equal(map.pool.years,5)
    assert.equal(active_cal.length,13)
    assert.deepEqual(active.angles.law,common.angles.law)
    assert.ok(active.angles.bearing.length===2 && active.angles.bearing.every(b=>b.length===8))
    assert.ok(active.angles.evidence.length===5 && active.angles.evidence.every(pair=>
      pair.length===2 && pair.every(e=>e.years===5 && e.wins<=e.years)))
    assert.ok(active.angles.fifth_cases>0 && active.angles.fifth.every(Number.isFinite))
    const {estimates,weight}=arm.fit.calibration
    for(const [i,pair] of estimates.entries()){
      const recover = e => e.years===0 ? 0 : Math.min(1,Math.max(0,e.slope)) *
        Math.sqrt(e.positive_years/e.years*e.sector.filter(x=>x>0).length/6)
      assert.equal(pair.length,2)
      close(weight[i],Math.min(...pair.map(recover)))
    }
    assert.equal(arm.mapStep, arm.eligible ? choose(map_cal) : 0)
    assert.equal(arm.activeStep, choose(active_cal))
    if (arm.mapStep===0) assert.equal(arm.mapHash,summary)
    if (!arm.fit.calibration.weight[0]) assert.equal(arm.mapHash,summary)
    if (arm.name==='quadrant') assert.equal(arm.fullHash,summary)
    for (const key of ['association','distance','gate','gate_xx','gate_xy','fit_cases','gate_cases'])
      assert.deepEqual(active[key],common[key])
    assert.ok(arm.numerical.coefficients>arm.numerical.fits && arm.numerical.fits>0)
    for (const v of [arm.numerical.squared_error,arm.numerical.peak_error]) {
      assert.ok(v.length===4 && v.every(x=>Number.isFinite(x) && x>=0))
    }
    assert.ok(arm.numerical.squared_error[3]<=sum(arm.numerical.squared_error.slice(0,3))/3+1e-12)
  }
})

test('recompute every primary map score and area budget from issued bytes', () => {
  const grid = new Cells(240)
  const maps = read(study + 'results/maps.bin')
  const n = grid.n
  assert.equal(n,73336)
  assert.equal(maps.length,16*n)
  assert.equal(sha(maps.subarray(0,4*n)), model.arms[0].mapHash)
  assert.ok(maps.subarray(4*n).equals(read('research/boundary/results/maps.bin').subarray(4*n)))
  const events = read('data/catalog.csv').toString().trim().split('\n').map(line=>line.split(',',5))
    .filter(row=>/^202[45]-/.test(row[1])).map(([,time,lat,lon,z])=>({year:time.slice(0,4),cell:grid.index(+lat,+lon),depth:+z}))
  for (const [i,name] of ['real',...controls].entries()) {
    const p = Array.from({length:n},(_,j)=>maps.readFloatLE((i*n+j)*4))
    assert.ok(p.every(x=>x>0) && Math.abs(sum(p)-1)<1e-6)
    const rank = new Uint32Array(n)
    p.map((_,j)=>j).sort((a,b)=>p[b]-p[a]||a-b).forEach((cell,j)=>{ rank[cell]=j+1 })
    const t = score.original.static
    for (const [part,list] of [[t.pooled,events],[t.regularDepth,events.filter(e=>e.depth!==10)],
      ...Object.entries(t.years).map(([year,s])=>[s,events.filter(e=>e.year===year)])]) {
      assert.equal(part.events,list.length)
      const r = part.models[name]
      assert.deepEqual(r.hits,areas.map(area=>list.filter(e=>rank[e.cell]<=Math.ceil(area*n)).length))
      close(r.meanLog,sum(list.map(e=>Math.log(p[e.cell])))/list.length)
    }
  }
})

test('independently count strict wins and ties, check paired blocks, baselines and consistency', () => {
  assert.equal(score.eligibleStarts,old.eligibleStarts)
  assert.equal(score.informativeStarts,old.informativeStarts)
  for (const r of reports) {
    const reportingPass = ['staticPinned','activePinned'].every(k=>['low','high'].every(regime=>{
      const s = r.sensitivity[k][regime]
      return ['history','fixed','shuffleMedian'].every(c=>s.real.every((x,j)=>x>s[c][j]))
    }))
    assert.equal(r.reportingPass,reportingPass)
    for (const task of tasks) {
      const t = r[task]
      assert.deepEqual(t.areas,areas)
      assert.equal(t.bootstrap.draws,2000)
      assert.equal(t.bootstrap.blocks,36*72*8)
      assert.equal(t.pooled.events,old[task].pooled.events)
      for (const s of [t.pooled,...Object.values(t.years)]) {
        const x = s.models.real
        const alternatives = ids.map(id=>s.models[id])
        const check = (d,measure) => {
          const v = alternatives.map(measure).sort((a,b)=>a-b)
          assert.equal(d.beaten,v.filter(z=>z<measure(x)).length)
          assert.equal(d.tied,v.filter(z=>z===measure(x)).length)
          assert.equal(d.median,v[499])
          close(d.mean,sum(v)/999)
        }
        check(s.shuffle.meanLog,a=>a.meanLog)
        for (const [i,h] of s.shuffle.hits.entries()) check(h,a=>a.hits[i])
        assert.equal(s.shuffle.beatenBoth,alternatives.filter(a=>a.hits[2]<x.hits[2] && a.meanLog<x.meanLog).length)
      }
      for (const c of controls) {
        const u = t.pooled.models[c]
        const base = old[task].pooled.models[c]
        assert.deepEqual(u.hits,base.hits)
        close(u.meanLog,base.meanLog)
        close(t.paired[c].logDiff,t.pooled.models.real.meanLog-u.meanLog)
        close(t.paired[c].hitRateDiff,(t.pooled.models.real.hits[2]-u.hits[2])/t.pooled.events)
      }
      const s = t.pooled.shuffle
      assert.equal(t.all999,s.beatenBoth===999)
      assert.equal(t.shufflePass,s.hits[2].beaten>=950 && s.meanLog.beaten>=950)
      let ok = t.shufflePass
      for (const c of ['history','fixed','shuffleMedian']) {
        const reference = sample=>c==='shuffleMedian' ?
          {hits:sample.shuffle.hits.map(h=>h.median),meanLog:sample.shuffle.meanLog.median} : sample.models[c]
        const samples = [t.pooled,...Object.values(t.years),...t.omitSector,t.regularDepth]
        if (task==='static') samples.push(t.firstPerMonth,t.independent)
        const wins = t.pooled.models.real.hits.filter((h,j)=>h>reference(t.pooled).hits[j]).length
        const pass = wins>=4 && samples.every(a=>a.models.real.hits[2]>reference(a).hits[2] &&
          a.models.real.meanLog>reference(a).meanLog)
        assert.equal(t.consistency[c].pass,pass)
        ok &&= pass
      }
      assert.equal(t.consistentWin,ok)
    }
    assert.equal(r.consistentWin,reportingPass && r.static.consistentWin && r.active.consistentWin)
  }
  assert.equal(score.consistentWin,score.original.consistentWin && score.tight.consistentWin)
})

test('separate geometry beyond quadrants, scale, distance, direction and common calibration', () => {
  assert.ok(score.bearing.maxRingDifference<1e-12)
  const components = score.components
  for (const key of ['original','tight']) {
    const primary = score[key], full = score.full[key]
    const start = key==='original'?1:1000
    for (const [name,index] of [['real',0],['quadrant',1999],...ids.map((id,i)=>[id,start+i])]) {
      const arm = model.arms[index]
      for (const task of tasks) {
        const p = primary[task].pooled.models[name]
        const option = task==='static'?arm.mapStep:arm.activeStep
        const reference = primary[task].pooled.models.summary
        if (!option) {
          close(p.meanLog,reference.meanLog)
          assert.deepEqual(p.hits,reference.hits)
        }

        if (task==='active') {
          close(p.meanLog,p.meanRingLog+p.meanWithinRingLog)
          if (option<9 && option%3===0) close(p.meanWithinRingLog,reference.meanWithinRingLog)
          if (option<3) close(p.meanRingLog,reference.meanRingLog)
        }
      }
    }
    const a = full.active.pooled.models
    const b = full.static.pooled.models
    close(b.quadrant.meanLog,b.summary.meanLog)
    assert.deepEqual(b.quadrant.hits,b.summary.hits)
    assert.equal(components.common[key].logTies,999)
    assert.equal(components.common[key].hitTies,999)
    for (const [split,id] of [['common','common'],['unrefined','unrefined'],['joint','real'],['sharedGate','sharedGate'],['raw','unguarded']]) {
      close(components[split].meanLog,a[id].meanLog-a.summary.meanLog)
      assert.equal(components[split].hits,a[id].hits[2])
    }
    for (const [year,s] of Object.entries(full.active.years)) {
      const inner=components['bearingNear'+year], outer=components['bearingFar'+year]
      assert.equal(inner.events+outer.events,s.events)
      close((inner.meanLog*inner.events+outer.meanLog*outer.events)/s.events,components['bearing'+year].meanLog)
      close(components['unrefined'+year].meanLog,s.models.unrefined.meanLog-s.models.summary.meanLog)
      close(components['distance'+year].meanLog+components['bearing'+year].meanLog,
        components['unrefined'+year].meanLog)
      close(components['distance'+year][key].meanLog+components['bearing'+year][key].meanLog,
        components['unrefined'+year][key].meanLog)
    }
    for (const [task,groups] of [['static',['quiet10','quietOther','cluster10','clusterOther']],
      ['active',['atLeast6','below6']],['active',['inner','outer']]]) {
      const t = full[task].pooled
      const offset = task==='active'?a.summary.meanLog:0
      assert.equal(sum(groups.map(g=>components[g].events)),t.events)
      assert.equal(sum(groups.map(g=>components[g].hits)),t.models.real.hits[2])
      close(sum(groups.map(g=>components[g].events*components[g].meanLog))/t.events+offset,t.models.real.meanLog)
      close(sum(groups.map(g=>components[g].events*components[g][key].meanLog))/t.events+offset,t.shuffle.meanLog.mean)
    }
  }
})

test('count the closed and matched start windows independently, using no depth or outcome features',()=>{
  const day = 86400000
  const start = Date.UTC(2024,0,1)
  const end = Date.UTC(2026,0,1)
  const rows = read('data/catalog.csv').toString().trim().split('\n').slice(1)
    .map(line=>line.split(',',6)).filter(row=>/^202[345]-/.test(row[1]) && Number(row[5])>=4.8)
    .map(([,stamp,lat,lon])=>{
      const time=Date.parse(stamp), p=Number(lat)*Math.PI/180, q=Number(lon)*Math.PI/180
      return {time, point:[Math.cos(p)*Math.cos(q),Math.cos(p)*Math.sin(q),Math.sin(p)]}
    }).sort((a,b)=>a.time-b.time)
  const annual = {2024:[0,0],2025:[0,0]}
  let eligible=0
  const open = new Set()
  for(let i=0;i<rows.length;i++){
    const e=rows[i]
    if(e.time<start)continue
    let j=i-1, last=-1, quiet=true
    for(;j>=0 && rows[j].time>=e.time-30*day;j--){
      const other=rows[j]
      if(other.time>=e.time || sum(e.point.map((v,k)=>v*other.point[k]))<Math.cos(100/6371))continue
      quiet=false
      if(open.has(j) && (last<0 || rows[last].time===other.time))last=j
    }
    if(last>=0){
      open.delete(last)
      const r=annual[new Date(rows[last].time).getUTCFullYear()]
      r[0]++
      const c=sum(e.point.map((v,k)=>v*rows[last].point[k]))
      if(Math.sqrt((1-c)/2)>=0.8*Math.sin(50/6371))r[1]++
    }
    if(quiet && e.time+30*day<end){eligible++;open.add(i)}
  }
  assert.equal(eligible,score.eligibleStarts)
  for(const [year,[n,far]] of Object.entries(annual)){
    assert.equal(n,score.original.active.years[year].events)
    assert.equal(far,score.components['bearingFar'+year].events)
  }
})

test('fifth-tile step preserves the top four across both evaluation years',()=>{
  const t=score.full.original.active
  for(const sample of [t.pooled,...Object.values(t.years)]){
    for(const j of [0,1,4]) assert.equal(sample.models.unrefined.hits[j],sample.models.real.hits[j])
  }
  const shared=score.full.original.active.pooled.models
  close(shared.quadrant.meanLog,shared.common.meanLog)
  assert.deepEqual(shared.quadrant.hits,shared.common.hits)
})
