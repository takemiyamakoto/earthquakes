// Descriptive summaries of the frozen forecasts. No calibration or refitting.
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { Cells } from '../src/outlook.ts'

const read = file => readFileSync(new URL('../' + file, import.meta.url))
const folder = 'research/boundary/results/'
const result = name => JSON.parse(read(folder + name + '.json'))
const model = result('model')
const score = result('score')
const windows = result('stability')
const shuffles = model.order.slice(4)
const real = model.arms[0]
const tasks = ['static', 'active']
const cap = task => task[0].toUpperCase() + task.slice(1)
const count = x => x.toLocaleString('en-US')
const log = x => x.toFixed(6)
const percent = x => (100 * x).toFixed(2) + '%'
const delta = (x, places = 0) => {
  const formatted = x.toFixed(places)
  return Number(formatted) === 0 ? (0).toFixed(places) : (x > 0 ? '+' : '') + formatted
}
const steps = index => Math.floor(index / 5) / 4 + ' / ' + (index % 5) / 4
const sample = (r, id) => id === 'pooled' ? r.pooled : r.years[id]
const wins = (r, id) => r.models.real.meanLog > r.models[id].meanLog &&
  r.models.real.hits[2] > r.models[id].hits[2]
const stages = [
  ['Original', score.variants.original],
  ['Cluster weighting', score.variants.clustered],
  ['Add cutoff training', { static:score.static, active:score.variants.joint.active }],
  ['Fix active distance', score],
]
const joint = (r, periods) => shuffles.filter(id => tasks.every(t =>
  periods.every(period => wins(sample(r[t], period), id)))).length

function table(title, columns, rows) {
  console.log('## ' + title + '\n')
  console.log('| ' + columns.join(' | ') + ' |')
  console.log('| --- |' + ' ---: |'.repeat(columns.length - 1))
  for (const row of rows) {
    assert.equal(row.length, columns.length)
    console.log('| ' + row.join(' | ') + ' |')
  }
  console.log()
}

function metrics(r, name) {
  if (name === 'median') return [count(r.shuffle.hits[2].median),log(r.shuffle.meanLog.median)]
  const m = r.models[name]
  return [count(m.hits[2]), log(m.meanLog)]
}

table('Pooled scores', ['Forecast','Static hits','Static mean log','Active hits','Active mean log'],
  [['real','Real depths'],['history','Improved history'],['fixed','Fixed 30 km'],
   ['median','Median of 999 shuffles'],['summary','Depth summary']].map(([id,name]) =>
    [name,...tasks.flatMap(t => metrics(score[t].pooled,id))]))

table('Year and shuffle comparisons',
  ['Task','Outcomes','Real hits','History','Fixed','Median','Beaten on hits','On log','On both','Hit ties','Log ties'],
  tasks.flatMap(t => ['2024','2025','pooled'].map(y => {
    const r = sample(score[t], y), s = r.shuffle
    return [cap(t) + ' ' + y, count(r.events), ...['real','history','fixed','median'].map(id => metrics(r,id)[0]),
      s.hits[2].beaten, s.meanLog.beaten, s.beatenBoth, s.hits[2].tied, s.meanLog.tied]
  })))

table('Mean log probability by year', ['Task', 'Real depths', 'History', 'Fixed', 'Median'],
  tasks.flatMap(t => ['2024', '2025'].map(year => [
    cap(t) + ' ' + year, ...['real', 'history', 'fixed', 'median'].map(id => metrics(score[t].years[year], id)[1])
  ])))

table('One change at a time', ['Stage','Static hits','Static mean log','Active hits','Active mean log',
  'Won all four pooled','Won all four pooled and in each year'],
  stages.map(([name,r]) => [name,...tasks.flatMap(t => metrics(r[t].pooled,'real')),
    joint(r,['pooled']),joint(r,['2024','2025','pooled'])]))

const reports = [...tasks.flatMap(t => stages.slice(0,t==='static'?3:4).map(([name,r]) =>
  [cap(t) + ' ' + (name === 'Fix active distance' ? 'fixed distance' : name.toLowerCase()),r[t]])),
  ['Static half step',score.variants.halfMap.static],['Active distance only',score.variants.distance.active],['Active half bearing',score.variants.halfBearing.active]]
table('Strict wins and matched changes',
  ['Stage','Hits','Mean log','Hits vs summary','Log vs summary','Beat on hits','On log','On both'],
  reports.map(([key,t]) => {
    const {models:m,shuffle:s}=t.pooled
    return [key,...metrics(t.pooled,'real'),delta(m.real.hits[2]-m.summary.hits[2]),
      delta(m.real.meanLog-m.summary.meanLog,7),s.hits[2].beaten,s.meanLog.beaten,s.beatenBoth]
  }))

table('Yearly changes against the depth summary',
  ['Diagnostic', 'Year', 'Hit change', 'Mean log change', 'Beat on hits', 'On log', 'On both'],
  [['Static half step', score.variants.halfMap.static], ['Active joint', score.variants.joint.active],
   ['Active half bearing', score.variants.halfBearing.active]].flatMap(([name, report]) =>
    Object.entries(report.years).map(([year, {models: m, shuffle: s}]) => [
      name, year, delta(m.real.hits[2] - m.summary.hits[2]),
      delta(m.real.meanLog - m.summary.meanLog, 7), s.hits[2].beaten, s.meanLog.beaten, s.beatenBoth
    ])))

table('Where the active log gain came from',
  ['Diagnostic', 'Distance', 'Bearing', 'Total', 'Won both scores pooled and in each year'],
  [['Original', score.variants.original.active], ['Cluster weighting', score.variants.clustered.active],
   ['Add cutoff training', score.variants.joint.active], ['Fix active distance', score.active],
   ['Half bearing', score.variants.halfBearing.active]].map(([label, r]) => {
    const {real, summary} = r.pooled.models
    const changes = ['meanRingLog', 'meanWithinRingLog', 'meanLog'].map(k => real[k] - summary[k])
    assert.ok(Math.abs(changes[0] + changes[1] - changes[2]) < 1e-12)
    return [label, ...changes.map(x => delta(x, 8)), shuffles.filter(id =>
      [r.pooled, ...Object.values(r.years)].every(row => wins(row, id))).length]
  }))

table('Choices on earlier data',
  ['Calibration period','Task','Original','Cluster weighting','With cutoff','Selected','Next hit change','Next total log change'],
  windows.flatMap(w => tasks.map(t => {
    const m=w[t]
    return [w.first+'–'+w.through,cap(t),...['original','clustered','joint','selected'].map(k=>steps(m[k])),
      m.following?delta(m.following.hitChange[2]):'—',m.following?delta(m.following.logGain,4):'—']
  })))

table('Impact of each fitted expert', ['Task and input','Parent weight','Local weight','Hits','Mean log'],
  tasks.flatMap(t=>model.experts.map((expert,i)=>{
    const m=t==='static'?real.global:real.active
    const {models}=score[t].pooled
    const other=models['without-'+expert]
    return [cap(t)+' '+expert,m.parent.factor[i].toFixed(5),m.local.factor[i].toFixed(5),
      delta(models.real.hits[2]-other.hits[2]),delta(models.real.meanLog-other.meanLog,7)]
  })))

table('Bearing controls', ['Correction','Hits','Mean log','Within-ring log','Changed caps','Replaced tiles'],
  [['Real selected','real',score.active.pooled.models.real,score.bearing.real.selected],
   ['Horizontal selected','bearingHistory',score.horizontal.bearingHistory,score.bearing.bearingHistory],
   ['Real half step','half',score.variants.halfBearing.active.pooled.models.real,score.bearing.real.half],
   ['Horizontal half step','halfHistory',score.horizontal.halfHistory,score.bearing.halfHistory]]
    .map(([name, ,m,row])=>[name,Array.isArray(m.hits)?m.hits[2]:m.hits,log(m.meanLog),
      log(m.meanWithinRingLog),row.changedCaps,row.replacedTiles]))

table('Area budgets', ['Real minus control', ...score.static.areas.map(a => Math.round(a*100)+'%')],
  tasks.flatMap(t=>['history','fixed','median'].map(k=>{
    const r=score[t].pooled
    const h=k==='median'?r.shuffle.hits.map(v=>v.median):r.models[k].hits
    return [cap(t)+' vs '+k,...r.models.real.hits.map((v,i)=>delta(v-h[i]))]
  })))

function interval(x,range,k,f=1) {
  const fmt=v=>delta(v*f,k)
  return fmt(x)+' ['+range.map(fmt).join(', ')+']'
}
table('Paired differences and 95% block resampling ranges', ['Real minus control','Hit rate in percentage points','Mean log'],
  tasks.flatMap(t=>['history','fixed','summary','shuffleMean'].map(k=>{
    const d=score[t].paired[k]
    return [cap(t)+' vs '+(k==='shuffleMean'?'mean shuffle':k),interval(d.hitRateDiff,d.hitRateInterval,3,100),
      interval(d.logDiff,d.logInterval,6)]
  })))

const {sensitivity:s}=score
table('Reduced samples', ['Subset', 'Outcomes', 'Real hits', 'History', 'Fixed', 'Real mean log', 'History', 'Fixed'],
  [['Static quiet', score.static.independent], ['Static first per cell-month', score.static.firstPerMonth],
   ['Static excluding 10 km', score.static.regularDepth], ['Active excluding 10 km', score.active.regularDepth]]
    .map(([name, r]) => [name, count(r.events),
      ...[0, 1].flatMap(i => ['real', 'history', 'fixed'].map(id => metrics(r, id)[i]))]))

table('Cluster and depth checks', ['Subset','Events','Weight','Real','History','Fixed','Median','Beat on hits','On log'],
  [['Static equal region-months',s.equalRegionMonths],['Static high default share',s.staticPinned.high],
    ['Static low default share',s.staticPinned.low],['Active equal blocks',s.equalSequenceBlocks],
    ['Active isolated starts',s.isolatedSequences],['Active high default share',s.activePinned.high],
    ['Active low default share',s.activePinned.low]].map(([name,r])=>
    [name,count(r.observations),count(Math.round(r.mass)),...['real','history','fixed','shuffleMedian'].map(k=>percent(r[k][0])),
      ...r.shuffleWins]))

const maps = read(folder+'maps.bin')
const grid = new Cells(240)
const indices = name=>{
  const start = grid.n*model.order.indexOf(name)
  const p = Array.from({length:grid.n},(_,i)=>maps.readFloatLE(4*(start+i)))
  const ranks = new Uint32Array(grid.n)
  p.map((_,i)=>i).sort((a,b)=>p[b]-p[a]||a-b).forEach((j,i)=>{ranks[j]=i+1})
  return {ranks,p}
}
const a=indices('real'),b=indices('summary')
const n=new Uint32Array(grid.n)
for(const row of read('data/catalog.csv').toString().split('\n')){
  const [,time,x,y]=row.split(',',4)
  if(/^202[45]-/.test(time)) n[grid.index(+x,+y)]++
}
assert.equal(n.reduce((sum,x)=>sum+x,0),score.static.pooled.events)
const threshold=score.static.selected[2]
const changes=[]
for(const [i,v] of n.entries()){
  if(!v || (a.ranks[i]<=threshold)===(b.ranks[i]<=threshold))continue
  changes.push([i,grid.lat[i].toFixed(3),grid.lon[i].toFixed(3),b.ranks[i],a.ranks[i],
    delta(100*(a.p[i]/b.p[i]-1),3)+'%',a.ranks[i]<=threshold?v:-v])
}
assert.equal(changes.reduce((sum,x)=>sum+x[6],0),
  score.static.pooled.models.real.hits[2]-score.static.pooled.models.summary.hits[2])
if (changes.length) table('Occupied cells crossing the 5% cutoff',
  ['Cell','Latitude','Longitude','Summary rank','Real rank','Probability change','Hit change'],changes)
