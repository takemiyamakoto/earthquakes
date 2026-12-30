// Descriptive tables only. All forecasts and choices come from the freeze.
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
const result = name => JSON.parse(readFileSync(new URL('../research/reliability/results/' + name + '.json', import.meta.url)))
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
table('Earlier selection', ['Task and steps', 'Hit change','Total log gain','Years gaining log','Chosen'],
  ['map','active'].flatMap(t=>real.fit[t+'_cal'].map((s,i)=>
    [t+' '+(t==='active'?cap(i):step(i)),signed(s.hits),signed(s.log,5),s.wins+' / '+s.years,
     i===real[t+'Step']?'Yes':''])))
const walk = real.walk
table('Earlier rolling comparisons', ['Year','Map step','Distance / bearing','Annual map hits','Map log','Two-year map hits','Map log','Annual active hits','Active log','Two-year active hits','Active log'],
  walk.filter(w=>w.year>=2015).map(w=>[w.year,step(w.annual.mapStep),cap(w.annual.activeStep),
    ...tasks.flatMap(t=>['annual','twoYear'].flatMap(k=>w[k][t].map((v,j)=>signed(v-w[t][j],j===0?0:4))))]))
const full = score.full.original
const diagnostic = ['depth','dip','oriented','curvature','crossing','real','unguarded','distance','direction']
table('Full-strength diagnostics', ['Inputs or check',...pair],
  diagnostic.map(k=>[k,...tasks.flatMap(t=>
    t === 'static' && ['distance','direction'].includes(k) ? ['—','—'] : metric(full[t].pooled.models[k]))]))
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
table('Annual versus two-year updates in second years', ['Task and update','Cases','Hits vs summary','Log gain per case','Positive log years'],
  tasks.flatMap(t=>['annual','twoYear'].map(k=>{
    const y=walk.filter(w=>w.year>=2015&&w.year%2===1)
    const rows=sum(y.map(w=>fit.folds[w.year-2004][t==='active'?'cases':'events']))
    const changes=y.map(w=>w[k][t].map((x,i)=>x-w[t][i]))
    return [t+' '+(k==='annual'?'annual':'two-year'),rows,signed(sum(changes.map(d=>d[0]))),
      signed(sum(changes.map(d=>d[1]))/rows,7),changes.filter(d=>d[1]>1e-10).length+' / '+changes.length]
  })))
table('Which active competitors changed direction',
  ['Shuffle set','Direction step','Models','Beaten on hits','Hit ties','On log','On both'],
  ['original','tight'].flatMap((name,n)=>{
    const r=score[name].active.pooled, arms=fit.arms.slice(1+999*n,1000+999*n)
    assert.ok(arms.every(a=>a.activeStep>=6))
    return [6,7,8].map(k=>{
      const keys=ids.filter((_,i)=>arms[i].activeStep===k)
      const count=fn=>keys.filter(id=>fn(r.models[id],id)).length
      const m=r.models.real
      return [name,step(k%3),keys.length,count(a=>a.hits[2]<m.hits[2]),count(a=>a.hits[2]===m.hits[2]),
        count(a=>a.meanLog<m.meanLog),count((_,id)=>pass(r,id))]
    }).filter(row=>row[2]>0)
  }))
table('Full active model by year',
  ['Year and set','Hits','Hit change vs summary','Mean log','Log change vs summary','Log change vs median','Beaten on hits','On log','On both'],
  ['original','tight'].flatMap(k=>Object.entries(score.full[k].active.years).map(([y,p])=>{
    const {real,summary}=p.models
    return [y+' '+k,real.hits[2],signed(real.hits[2]-summary.hits[2]),real.meanLog.toFixed(6),
      signed(real.meanLog-summary.meanLog,7),signed(real.meanLog-p.shuffle.meanLog.median,7),p.shuffle.hits[2].beaten,p.shuffle.meanLog.beaten,p.shuffle.beatenBoth]
  })))
