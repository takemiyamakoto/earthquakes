// Only validation years. Compare the same issued map on all events and
// one per cell per UTC month. Train on 2004–15 before each comparison.
import assert from 'node:assert/strict'
import { readFileSync,writeFileSync } from 'node:fs'
import { prefix } from './response-prepare.mjs'
import { build,dir,hashes,inputs } from './novel-prepare.mjs'
import { choices } from './train-novel.mjs'
import { mask } from '../src/learning.ts'
import { forecast } from '../src/response.ts'
import { day } from '../src/feed.ts'

const json=p=>JSON.parse(readFileSync(p))
const codes=hashes(['scripts/train-novel.mjs','scripts/novel-validate.mjs',...inputs])
export function load(key,choice,arm) {
  const item=json(dir+[key,choice,arm].join('-')+'.json')
  for(const [path,sha] of Object.entries({...item.inputs,...item.code}))assert.equal(sha,codes[path],path)
  return item.rule
}
const record=(names,f)=>Object.fromEntries(names.map(k=>[k,f(k)]))
const plans=Object.keys(choices)
const scores=()=>({events:0,hits:0,log:0})
export function check(year){
  assert([2016,2018,2020,2022].includes(year))
  const rules=record(plans,k=>load('early',k,'novel'))
  const earlier=forecast(prefix(year),json('public/data/response-model.json').early.response,'response')
  const {days,frame,n}=build(year,'early')
  const names=['response',...plans,...plans.map(k=>k+'Still')]
  const summary=record(['all','first'],()=>record(names,scores))
  const maps=record(names,()=>new Float64Array(n))
  const array=Object.values(rules).map(b=>Float64Array.from([...b.history,...b.activity,...b.shape]))
  const full=plans.map(k=>maps[k]), still=plans.map(k=>maps[k+'Still'])
  const x=new Float64Array(36)
  for(let t=0;t<days.length-1;t++){
    const f=frame(t)
    if(!f.observed.length) continue
    maps.response=earlier.map(Date.UTC(year,0)+t*day)
    for(let i=0;i<n;i++){
      f.features(i,x)
      for(let k=0;k<array.length;k++){
        const b=array[k]
        let v=0
        for(let m=0;m<24;m++)v+=x[m]*b[m]
        still[k][i]=f.r[i]*Math.exp(Math.max(-5,Math.min(5,v)))
        for(let m=24;m<36;m++)v+=x[m]*b[m]
        full[k][i]=f.r[i]*Math.exp(Math.max(-5,Math.min(5,v)))
      }
    }
    const seen=new Set(f.seen)
    const ids=f.observed.filter(i=>{if(seen.has(i))return false;seen.add(i);return true})
    for(const k of names){
      const p=maps[k]
      let z=0
      for(let i=0;i<n;i++)z+=p[i]
      const a=mask(p)
      for(const key of ['all','first']){
        const s=summary[key][k]
        for(const i of key==='all'?f.observed:ids){
          s.events++
          s.hits+=a[i]
          s.log+=Math.log(p[i]/z)
        }
      }
    }
    if(t%200===0)console.log(t,new Date().toISOString())
  }
  const target=json('public/data/response-model.json').validation.response.find(row=>row.year===year)
  const r=summary.all.response
  assert.equal(r.hits,target.hits)
  assert(Math.abs(r.log/r.events-target.log)<1e-9)
  writeFileSync(dir+'val-'+year+'.json',JSON.stringify({codes,summary,rules}))
}
export function pool(){
  let summary
  const windows={}
  for(const year of [2016,2018,2020,2022]){
    const file=json(dir+'val-'+year+'.json')
    assert.deepEqual(file.codes,codes)
    for(const k of plans)assert.deepEqual(load('early',k,'novel'),file.rules[k])
    windows[year]=file.summary
    if(!summary){summary=structuredClone(file.summary);continue}
    for(const a in summary) for(const k in summary[a])for(const v in summary[a][k])summary[a][k][v]+=file.summary[a][k][v]
  }
  for(const s of [summary,...Object.values(windows)])for(const a in s) for(const k in s[a])s[a][k].log/=s[a][k].events
  // One pre-test objective. Give distinct cell-months twice the weight.
  // A 1 pp change in coverage is worth 0.05 nats/event.
  const score=(k,a)=>summary[a][k].log+5*summary[a][k].hits/summary[a][k].events
  const merit=k=>score(k,'all')+2*score(k,'first')
  const choice=plans.toSorted((a,b)=>merit(b)-merit(a))[0]
  return {summary,windows,choice}
}
if(import.meta.main) {
  if(process.argv[2]==='pool'){
    const {summary,choice}=pool()
    console.table(summary.all)
    console.table(summary.first)
    console.log('Choice',choice)
  }else check(+process.argv[2])
}
