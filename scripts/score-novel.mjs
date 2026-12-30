// Score the sealed field using the website's exact daily maps. No fits.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { verify } from './novel-lock.mjs'
import { controls, eligible, priorCells } from './novel-controls.mjs'
import { report } from './novel-report.mjs'
import { staticFirst } from './novel-static.mjs'
import { staticReport } from './score-response.mjs'
import { novelReplay,end } from '../src/novel-replay.ts'
import { day,reports } from '../src/feed.ts'
import { mask,firstIssue } from '../src/learning.ts'
import { Cells } from '../src/outlook.ts'

const read=p=>readFileSync(p)
const sha=p=>createHash('sha256').update(read(p)).digest('hex')
const data=name=>JSON.parse(read('public/data/'+name+'.json'))
const bytes=name=>Uint8Array.from(read('public/data/novel-'+name+'.bin')).buffer
export function archive(){
  verify()
  const cells=new Cells(240)
  const raw=read('public/data/frontier.bin')
  const base=Float64Array.from({length:cells.n},(_,i)=>raw.readFloatLE(4*(3*cells.n+i)))
  const catalog=reports(read('data/catalog.csv').toString()).map(({id,lat,lon,time,mag})=>({
    id,lat,lon,time:Math.round(time*day),mag,
  }))
  return novelReplay(cells,base,data('discovery-volume'),catalog,data('novel-model'),bytes('small'),bytes('prior'))
}
function rank(p,i) {
  let r=1
  for(let k=0;k<p.length;k++) if(p[k]>p[i] || (p[k]===p[i]&&k<i))r++
  return r
}
const comparable=['novel','still','coupled','largeOnly']
function run(){
  const old=controls(), forecast=archive()
  const days=Map.groupBy(old,r=>Math.floor(r.time/day)*day)
  const previous=priorCells()
  const flips=[]
  let changed=0
  for(let t=firstIssue;t<end;t+=day){
    const events=days.get(t)??[]
    const blocked=previous(t,events.map(e=>e.cell))
    const maps=forecast.maps(t)
    const areas={}
    for(const k of comparable){
      const p=maps[k]
      let sum=0
      for(let i=0;i<p.length;i++)sum+=p[i]
      assert(Math.abs(sum-1)<1e-9 && p.length===73336)
      const area=mask(p), condition=eligible(p,blocked)
      areas[k]=area
      for(const e of events){
        const i=e.cell
        e.hit[k]=area[i]
        e.log[k]=Math.log(p[i])
        if(e.first){
          assert(!blocked.has(i))
          e.hitFirst[k]=condition.selected[i]
          e.logFirst[k]=Math.log(p[i]/condition.mass)
        }
      }
    }
    for(let i=0;i<maps.novel.length;i++) if(areas.novel[i]&&!areas.still[i])changed++
    for(const e of events){
      if(e.hit.novel===e.hit.still)continue
      const {id,cell,lat,lon,mag,ten,first}=e
      flips.push({issue:new Date(t).toISOString().slice(0,10),id,cell,lat,lon,mag,ten,first,
        change:e.hit.novel?'gained':'lost',rank:rank(maps.novel,cell),otherRank:rank(maps.still,cell),
        logRatio:e.log.novel-e.log.still})
    }
    if((t-firstIssue)/day%100===0)console.log((t-firstIssue)/day,'issues',new Date().toISOString())
  }
  const result=report(old)
  const staticMaps=staticReport({events:old.length,response:result.all.scores.novel})
  const {scores,comparisons}=result.all
  assert.equal(comparisons.still.gained+comparisons.still.lost,flips.length)
  const check=['public/data/novel-lock.json','public/data/novel-small.bin','public/data/novel-small.json',
    'data/catalog.csv','public/data/response-score.json']
  const controlDigest=JSON.parse(read('.cache/footprint/novel/controls.json')).rowsSha256
  const output={hashes:Object.fromEntries(check.map(p=>[p,sha(p)])),controlDigest,selected:3667,changed,
    ...result,flips,staticMaps,staticFirst:staticFirst(old)}
  verify()
  const file='public/data/novel-score.json'
  const body=JSON.stringify(output,null,2)+'\n'
  if(process.argv[2]==='--check')assert.equal(sha(file),createHash('sha256').update(body).digest('hex'))
  else writeFileSync(file,body,{flag:'wx'})
  console.table(scores)
  console.table(result.first.scores)
}
if(import.meta.main)run()
