import { writeFileSync,readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { build,dir } from './novel-prepare.mjs'
import { load } from './novel-validate.mjs'
import { update } from './novel-update.mjs'
import { issue } from '../src/novel.ts'
import { mask } from '../src/learning.ts'
const empty=()=>({hits:0,log:0})
const record=()=>({events:0,still:empty(),novel:empty()})
const samples=['all','first'], arms=['still','novel']
export function validation(){
  const rule=update('early')
  const total={all:record(),first:record()}
  for(const year of [2016,2018,2020,2022]){
    const {result,trained}=JSON.parse(readFileSync(dir+'margin-test-'+year+'.json'))
    assert.deepEqual(rule,trained)
    for(const s of samples){
      total[s].events+=result[s].events
      for(const k of arms){
        total[s][k].hits+=result[s][k].hits
        total[s][k].log+=result[s][k].log
      }
    }
  }
  for(const s of samples)for(const k of arms)total[s][k].log/=total[s].events
  return {rule,total}
}
function run(year){
  assert([2016,2018,2020,2022].includes(year))
  const trained=update('early')
  const rule={...load('early','edge','rigid'),shape:trained.shape}
  const data=build(year,'early')
  const result={all:record(),first:record()}
  for(let t=0;t<data.days.length-1;t++){
    const f=data.frame(t)
    if(!f.observed.length)continue
    const blocked=new Set(f.seen)
    const first=f.observed.filter(i=>{if(blocked.has(i))return false;blocked.add(i);return true})
    result.first.events+=first.length
    result.all.events+=f.observed.length
    for(const k of arms){
      const p=issue(f,rule,k==='still')
      const a=mask(p)
      for(const s of samples)for(const i of s==='first'?first:f.observed){
        result[s][k].hits+=a[i]
        result[s][k].log+=Math.log(p[i])
      }
    }
  }
  writeFileSync(dir+'margin-test-'+year+'.json',JSON.stringify({result,trained}))
  console.log(year,result)
}
if(import.meta.main){
  if(process.argv[2]==='pool')console.log(validation().total)
  else run(+process.argv[2])
}
