// Descriptive tables only. All forecasts and choices come from the freeze.
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
const result = name => JSON.parse(readFileSync(new URL('../research/contrastive/results/' + name + '.json', import.meta.url)))
const fit = result('model')
const score = result('score')
const real = fit.arms[0]
const tasks = ['static', 'active']
const sum = a => a.reduce((x, y) => x+y, 0)
const signed = (x, n = 0) => Math.abs(x) < 0.5 * 10 ** -n ? (0).toFixed(n) : (x > 0 ? '+' : '') + x.toFixed(n)
const step = k => fit.steps[k]
const cap = k => [step(Math.floor(k / 3)), step(k % 3)].join(' / ')
const ids = fit.arms.slice(1,1000).map(a => a.name)
const table = (title, cols, rows) => {
  console.log('### ' + title + '\n')
  const row = r => {
    assert.equal(r.length, cols.length)
    console.log('| ' + r.join(' | ') + ' |')
  }
  row(cols)
  row(cols.map((_,i) => i ? '---:' : '---'))
  rows.forEach(row)
  console.log()
}
const pass = (r, name) => r.models.real.hits[2] > r.models[name].hits[2] &&
  r.models.real.meanLog > r.models[name].meanLog
const both = (r, all) => ids.filter(name => tasks.every(t => pass(r[t].pooled,name) &&
  (!all || Object.values(r[t].years).every(y => pass(y,name))))).length
const metric = p => [p.hits[2],p.meanLog.toFixed(6)]
const median = r => [r.shuffle.hits[2].median,r.shuffle.meanLog.median.toFixed(6)]
const compared = ['real','history','fixed','summary']
const labels = ['Selected real depths','Improved history','Fixed 30 km','Shared summary']
const pair = ['Map hits','Map mean log','Active hits','Active mean log']
table('Both years combined', ['Forecast', ...pair], [
  ...compared.map((id,i) => [labels[i], ...tasks.flatMap(t => metric(score.original[t].pooled.models[id]))]),
  ...['original','tight'].map(id => [id === 'tight' ? 'Quadrant median' : 'Original median',
    ...tasks.flatMap(t => median(score[id][t].pooled))])
])
for (const t of tasks) {
  const cases = r => [r.pooled,r.years['2024'],r.years['2025']]
  table(t === 'static' ? 'Static maps' : 'Active sequences',
    ['Year and control set','Cases','Real hits','History','Fixed','Median','Beaten on hits','On log','On both','Hit ties','Log ties'],
    ['original','tight'].flatMap(id => cases(score[id][t]).map((r,i) => {
      const s = r.shuffle
      return [['Pooled','2024','2025'][i] + ' ' + id, r.events,
        ...compared.slice(0,3).map(k => r.models[k].hits[2]),s.hits[2].median,
        s.hits[2].beaten,s.meanLog.beaten,s.beatenBoth,s.hits[2].tied,s.meanLog.tied]
    })))
}
table('Annual mean log probability', ['Task and year','Real','History','Fixed','Summary','Original median','Quadrant median'],
  tasks.flatMap(t => Object.entries(score.original[t].years).map(([y,r]) =>
    [t+' '+y,...compared.map(k=>metric(r.models[k])[1]),median(r)[1],median(score.tight[t].years[y])[1]])))
table('Joint wins against the same assignments',['Steps and comparison','All four pooled','Pooled and in both years','Pass'],
  [['Selected',score],['Full',score.full]].flatMap(([title,r])=>['original','tight'].map(k=>
    [title+' '+k,both(r[k],false),both(r[k],true),r[k].consistentWin ? 'Yes' : 'No'])))
table('Earlier selection', ['Task and steps', 'Hit change','Total log gain','Low default','High default','Years gaining log','Chosen'],
  ['map','active'].flatMap(t=>real.fit[t+'_cal'].map((s,i)=>
    [t+' '+(t==='active'?cap(i):step(i)),signed(s.hits),signed(s.log,5),...s.strata.map(x=>signed(x,5)),s.wins+' / '+s.years,
     i===real[t+'Step']?'Yes':''])))
const gate = real.fit.map
table('Earlier static reporting checks',['Comparison','Total log gain','Low default','High default','Years gaining log'],
  [['Protected vs summary',gate.protected],['Free vs protected',gate.regional],['Free vs summary',gate.combined]]
    .map(([name,s])=>[name,signed(s.log,5),...s.strata.map(x=>signed(x,5)),s.wins+' / '+s.years]))
table('Annual forecasts before each update',['Year','Map step','Distance / direction','Map hit change','Map log gain','Active hit change','Active log gain'],
  real.walk.filter(w=>w.year>=2015).map(w=>[w.year,step(w.annual.mapStep),cap(w.annual.activeStep),
    ...tasks.flatMap(t=>w.annual[t].map((v,j)=>signed(v-w[t][j],j===0?0:5)))]))
const full = score.full.original
const diagnostic = ['summary','quadrant','real','unguarded','distance','direction','sharedGate','common']
table('Full-strength diagnostics', ['Inputs or check',...pair],
  diagnostic.map(k=>[k,...tasks.flatMap(t=>
    t === 'static' && ['distance','direction','sharedGate','common'].includes(k) ? ['—','—'] : metric(full[t].pooled.models[k]))]))
table('Full-strength shuffle comparisons', ['Task and set','Real hits','Median hits','Beaten on hits','Real mean log','Median log','On log','On both'],
  tasks.flatMap(t=>['original','tight'].map(k=>{
    const r=score.full[k][t].pooled, s=r.shuffle
    return [t+' '+k,r.models.real.hits[2],s.hits[2].median,s.hits[2].beaten,metric(r.models.real)[1],median(r)[1],s.meanLog.beaten,s.beatenBoth]
  })))
table('Randomized orientations', ['Task and strength','Beaten on hits','Hit ties','On log','Log ties','On both'],
  tasks.flatMap(t=>[['selected',score.original],['full',full]].map(([name,r])=>{
    const p=r[t].pooled, z=p.models.real
    const rows=Object.entries(p.models).filter(([k])=>k.startsWith('rotation'))
    assert.equal(rows.length,19)
    const count=fn=>rows.filter(([k,x])=>fn(x,k)).length
    return [t+' '+name,count(x=>x.hits[2]<z.hits[2]),count(x=>x.hits[2]===z.hits[2]),
      count(x=>x.meanLog<z.meanLog),count(x=>x.meanLog===z.meanLog),count((x,k)=>pass(p,k))]
  })))
table('Changes in hit count by area',['Real minus reference','2%','4%','5%','6%','10%'],
  tasks.flatMap(t=>['history','fixed','original','tight'].map(k=>{
    const p=score.original[t].pooled
    const ref=p.models[k]?.hits ?? score[k][t].pooled.shuffle.hits.map(x=>x.median)
    return [t+' vs '+k,...ref.map((n,i)=>signed(p.models.real.hits[i]-n))]
  })))
const interval=(v,range,n,s=1)=>signed(v*s,n)+' ['+range.map(x=>signed(x*s,n)).join(', ')+']'
table('Paired differences and 95% block ranges', ['Real minus reference','Hit rate in percentage points','Mean log'],
  tasks.flatMap(t=>['history','fixed','summary','original','tight'].map(k=>{
    const p=score.original[t].paired[k] ?? score[k][t].paired.shuffleMean
    return [t+' vs '+k+(k in score.original[t].paired?'':' mean'),interval(p.hitRateDiff,p.hitRateInterval,3,100),interval(p.logDiff,p.logInterval,6)]
  })))
table('Reduced samples',['Subset','Outcomes','Real hits','History','Fixed','Real mean log','History','Fixed'],
  [['Static quiet',score.original.static.independent],['Static first per cell-month',score.original.static.firstPerMonth],
   ['Static excluding 10 km',score.original.static.regularDepth],['Active excluding 10 km',score.original.active.regularDepth]]
    .map(([name,r])=>[name,r.events,...[0,1].flatMap(i=>compared.slice(0,3).map(id=>metric(r.models[id])[i]))]))
const s = score.original.sensitivity
table('Grouping and historical reporting checks',['Subset','Cases','Weight','Real hits %','History %','Fixed %','Real mean log','History','Fixed'],
  [['Equal static region-months',s.equalRegionMonths],['Static high default share',s.staticPinned.high],['Static low default share',s.staticPinned.low],
   ['Equal sequence blocks',s.equalSequenceBlocks],['Isolated sequences',s.isolatedSequences],
   ['Active high default share',s.activePinned.high],['Active low default share',s.activePinned.low]].map(([name,r])=>
    [name,r.observations,Math.round(r.mass),...[0,1].flatMap(i=>compared.slice(0,3).map(id=>i===0?(r[id][i]*100).toFixed(2):r[id][i].toFixed(6)))]))
table('Full active model by year',
  ['Year and set','Hits','Hit change vs summary','Mean log','Log change vs summary','Log change vs median','Beaten on hits','On log','On both'],
  ['original','tight'].flatMap(k=>Object.entries(score.full[k].active.years).map(([y,p])=>{
    const {real,summary}=p.models
    return [y+' '+k,real.hits[2],signed(real.hits[2]-summary.hits[2]),real.meanLog.toFixed(6),
      signed(real.meanLog-summary.meanLog,7),signed(real.meanLog-p.shuffle.meanLog.median,7),p.shuffle.hits[2].beaten,p.shuffle.meanLog.beaten,p.shuffle.beatenBoth]
  })))
const selections = [fit.arms.slice(0,1),fit.arms.slice(1,1000),fit.arms.slice(1000,1999)]
table('Which corrections survived selection',
  ['Fit','Eligible maps','Regional releases','Map used','Distance used','Direction used','Both active'],
  selections.map((arms,i)=>[['Real','Original','Tight'][i],
    ...[a=>a.eligible,a=>a.released,a=>a.mapStep>0,a=>a.activeStep>=3,a=>a.activeStep%3!==0,
      a=>a.activeStep>=3 && a.activeStep%3!==0].map(f=>arms.filter(f).length)]))
table('Numerical agreement with continuous ridge',
  ['Fits','Regressions','Coefficients','Scale 1','Scale 2','Scale 3','Average','Peak error of average'],
  selections.map((arms,i)=>{
    const n = sum(arms.map(a=>a.numerical.coefficients))
    return [['Real','Original','Tight'][i],sum(arms.map(a=>a.numerical.fits)),n,
      ...[0,1,2,3].map(k=>Math.sqrt(sum(arms.map(a=>a.numerical.squared_error[k]))/n).toExponential(3)),
      Math.max(...arms.map(a=>a.numerical.peak_error[3])).toExponential(3)]
  }))
const components = score.components
const split = (label,keys,names) => table(label,
  ['Comparison','Cases','Hits','Mean log','Over original mean','Over tight mean','Original hit wins','Original log wins','Tight hit wins','Tight log wins'],
  keys.map((key,i)=>{
    const r=components[key]
    assert.equal(r.original.logWins+r.original.logTies<=999,true)
    return [names[i],r.events,r.hits,signed(r.meanLog,7),signed(r.meanLog-r.original.meanLog,7),signed(r.meanLog-r.tight.meanLog,7),
      r.original.hitWins,r.original.logWins,r.tight.hitWins,r.tight.logWins]
  }))
split('Full static results by quiet status and reported depth',
  ['quiet10','quietOther','cluster10','clusterOther'],
  ['Quiet at 10 km','Quiet excluding 10 km','Clustered at 10 km','Clustered excluding 10 km'])
split('Distance and direction separately',
  ['distance2024','bearing2024','distance2025','bearing2025'],
  ['Distance 2024','Direction 2024','Distance 2025','Direction 2025'])
split('Reliability weight and magnitude checks',
  ['common','joint','sharedGate','raw','sharedGate2024','sharedGate2025','raw2024','raw2025','below6','atLeast6','inner','outer'],
  ['Common distance only','Full joint','Shared weight','Weight one','Shared weight 2024','Shared weight 2025','Weight one 2024','Weight one 2025','Below M6','M6 and larger','Inner three rings','Outer two rings'])
const prior = JSON.parse(readFileSync(new URL('../research/reliability/results/score.json',import.meta.url)))
table('Change from the previous experiment',['Task and strength','Hits before','Hits now','Log change','Original log wins before','Now','Tight log wins before','Now'],
  tasks.flatMap(t=>[['selected',prior,score],['full',prior.full,score.full]].map(([label,a,b])=>{
    const p=a.original[t].pooled.models.real, q=b.original[t].pooled.models.real
    return [t+' '+label,p.hits[2],q.hits[2],signed(q.meanLog-p.meanLog,7),
      ...['original','tight'].flatMap(k=>[a,b].map(r=>r[k][t].pooled.shuffle.meanLog.beaten))]
  })))

// Independently recover the quiet/depth subgroups from the catalog for the
// controls. Include December 2023 neighbors across the first date boundary.
import { Cells } from '../src/outlook.ts'
const grid = new Cells(240)
const input = file=>readFileSync(new URL('../'+file,import.meta.url))
const mapBytes = input('research/contrastive/results/maps.bin')
const catalog = input('data/catalog.csv').toString().trim().split('\n').map(s=>s.split(',',6))
  .filter(row=>/^202[345]-/.test(row[1]) && Number(row[5])>=4.8)
  .map(([,utc,lat,lon,depth])=>{
    const a=+lat*Math.PI/180,b=+lon*Math.PI/180
    return {time:Date.parse(utc),year:+utc.slice(0,4),ten:+depth===10,cell:grid.index(+lat,+lon),
      point:[Math.cos(a)*Math.cos(b),Math.cos(a)*Math.sin(b),Math.sin(a)]}
  }).sort((a,b)=>a.time-b.time)
const groups={quiet10:[],quietOther:[],cluster10:[],clusterOther:[]}
for (const [i,event] of catalog.entries()) {
  if (event.year<2024) continue
  let quiet=true
  for (let j=i-1;j>=0;j--) {
    const earlier=catalog[j]
    if (event.time-earlier.time>30*86400000) break
    if (earlier.time<event.time && sum(earlier.point.map((x,k)=>x*event.point[k]))>=Math.cos(100/6371)) {
      quiet=false
      break
    }
  }
  groups[(quiet?'quiet':'cluster')+(event.ten?'10':'Other')].push(event.cell)
}
const checks = [1,2,3].map(k=>{
  const prob = Array.from({length:grid.n},(_,i)=>mapBytes.readFloatLE((k*grid.n+i)*4))
  const top=new Set(prob.map((_,i)=>i).sort((i,j)=>prob[j]-prob[i]||i-j).slice(0,Math.ceil(0.05*grid.n)))
  return list=>[list.filter(i=>top.has(i)).length,sum(list.map(i=>Math.log(prob[i])))/list.length]
})
table('Full static differences by reporting and activity',
  ['Sample','Hits vs history','Log vs history','Hits vs fixed','Log vs fixed','Hits vs summary','Log vs summary'],
  Object.entries(groups).map(([key,rows],i)=>{
    const r=components[key]
    assert.equal(rows.length,r.events)
    return [['Quiet at 10 km','Other quiet','Clustered at 10 km','Other clustered'][i],...checks.flatMap(measure=>{
      const [hits,log]=measure(rows)
      return [signed(r.hits-hits),signed(r.meanLog-log,7)]
    })]
  }))
table('Excluding outcomes reported at exactly 10 km',
  ['Task and steps','Cases','Real hits','History','Fixed','Real log','History log','Fixed log','Original hit wins','Original log wins','Tight hit wins','Tight log wins'],
  [['Static selected',score,'static'],['Static full',score.full,'static'],['Active selected and full',score,'active']].map(([label,set,t])=>{
    const r=set.original[t].regularDepth
    return [label,r.events,...[0,1].flatMap(i=>compared.slice(0,3).map(k=>metric(r.models[k])[i])),
      ...['original','tight'].flatMap(k=>{
        const d=set[k][t].regularDepth.shuffle
        return [d.hits[2].beaten,d.meanLog.beaten]
      })]
  }))
