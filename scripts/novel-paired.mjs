// Post-replay attribution only. No additional fit, selection, or changes to
// either of the two already scored models. Reuse the browser comparison.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { verify } from './novel-lock.mjs'
import { controls,eligible,priorCells } from './novel-controls.mjs'
import { report } from './novel-report.mjs'
import { novelReplay,end } from '../src/novel-replay.ts'
import { reports, day } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'
import { firstIssue,mask } from '../src/learning.ts'

verify()
const sha=p=>createHash('sha256').update(readFileSync(p)).digest('hex')
const json=k=>JSON.parse(readFileSync('public/data/'+k+'.json'))
const bytes=k=>Uint8Array.from(readFileSync('public/data/novel-'+k+'.bin')).buffer
const published=json('novel-score')
const cells=new Cells(240)
const raw=readFileSync('public/data/frontier.bin')
const base=Float64Array.from({length:cells.n},(_,i)=>raw.readFloatLE(4*(3*cells.n+i)))
const catalog=reports(readFileSync('data/catalog.csv','utf8')).map(({id,lat,lon,time,mag})=>
  ({id,lat,lon,time:Math.round(time*day),mag}))
const model=json('novel-model')
const main=novelReplay(cells,base,json('discovery-volume'),catalog,model,bytes('small'),bytes('prior'))
const joint=novelReplay(cells,base,json('discovery-volume'),catalog,
  {...model,rules:{...model.rules,novel:model.coupled}},bytes('small'),bytes('prior'))
const rows=controls()
const byDay=Map.groupBy(rows,r=>Math.floor(r.time/day)*day)
const previous=priorCells()
function position(p,i){
  let rank=1
  for(let k=0;k<p.length;k++)if(p[k]>p[i]||p[k]===p[i]&&k<i)rank++
  return rank
}
const cut=(p,a)=>p.reduce((v,z,i)=>a[i]?Math.min(v,z):v,1)
function explain(e,time,{p,other}){
  const i=e.cell
  return {issue:new Date(time).toISOString().slice(0,10),id:e.id,cell:i,lat:e.lat,lon:e.lon,
    mag:e.mag,first:e.first,ten:e.ten,rank:position(p,i),otherRank:position(other,i),
    change:mask(p)[i]?'gained':'lost',logRatio:Math.log(p[i]/other[i]),
    logCut:Math.log(cut(p,mask(p))/cut(other,mask(other)))}
}
const original=published.flips.map(e=>explain(e,Date.parse(e.issue),main.snapshot(Date.parse(e.issue),'novel')))
const flips=[]
const output=[]
let changed=0
for(let t=firstIssue;t<end;t+=day){
  const batch=byDay.get(t)??[]
  const blocked=previous(t,batch.map(e=>e.cell))
  const snapshot=joint.snapshot(t,'novel')
  const maps={novel:snapshot.p,still:snapshot.other}
  const selected={},conditional={}
  for(const [k,p] of Object.entries(maps)){
    selected[k]=mask(p)
    conditional[k]=eligible(p,blocked)
  }
  for(let i=0;i<cells.n;i++)changed+=selected.novel[i]&&!selected.still[i]?1:0
  for(const e of batch){
    const r={...e,hit:{},log:{},hitFirst:{},logFirst:{}}
    for(const [k,p] of Object.entries(maps)){
      r.hit[k]=selected[k][e.cell]
      r.log[k]=Math.log(p[e.cell])
      if(e.first){
        r.hitFirst[k]=conditional[k].selected[e.cell]
        r.logFirst[k]=Math.log(p[e.cell]/conditional[k].mass)
      }
    }
    if(r.hit.novel!==r.hit.still)flips.push(explain(e,t,snapshot))
    output.push(r)
  }
  if((t-firstIssue)/day%100===0)console.log((t-firstIssue)/day,new Date().toISOString())
}
const result=report(output)
for(const key of ['all','first','eligible','withoutTen'])
  assert.deepEqual(result[key].scores.novel,published[key].scores.coupled)
const file='public/data/novel-paired.json'
const body=JSON.stringify({note:'Post-replay joint training attribution. Here novel denotes the locked joint fit and still is its shape step disabled.',
  code:sha('scripts/novel-paired.mjs'),primary:sha('public/data/novel-score.json'),changed,original,flips,...result},null,2)+'\n'
if(process.argv[2]==='--check')assert.equal(readFileSync(file,'utf8'),body)
else writeFileSync(file,body,{flag:'wx'})
console.log(result.first, result.all)
