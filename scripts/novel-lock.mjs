// Immutable experiment manifest. Only the independent replay reads test labels.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { checkResponse } from './response-lock.mjs'
const path = 'public/data/novel-'
const sha = p => createHash('sha256').update(readFileSync(p)).digest('hex')
const files = [
  'scripts/novel-prepare.mjs','scripts/train-novel.mjs','scripts/novel-validate.mjs',
  'scripts/novel-lock.mjs','scripts/score-novel.mjs','scripts/novel-report.mjs',
  'scripts/novel-check-dev.mjs','scripts/novel-margin.mjs','scripts/novel-update.mjs',
  'scripts/novel-controls.mjs','scripts/novel-static.mjs','scripts/novel-small.mjs','src/novel.ts','src/novel-geometry.ts',
  'src/novel-small.ts','src/novel-replay.ts','src/deform.ts','public/data/response-lock.json',
  'public/data/response-model.json','public/data/novel-model.json','public/data/novel-prior.bin',
  'public/data/discovery-volume.json','public/data/frontier.bin',
]
function store(name, value, check) {
  if (check) assert.deepEqual(readFileSync(path+name),Buffer.from(value),name)
  else writeFileSync(path+name,value,{flag:'wx'})
}
function manifest() {
  checkResponse()
  return {
    through: 2023, training: [2004,2023], validation: [2016,2023], start:'2024-01-01', endExclusive:'2026-01-01',
    target:'M4.8+ epicenter, top 3667 of 73336 cells and mean log probability',
    primary:'One daily map scored on all events and again on the first in each cell per UTC month. Both scores must strictly beat each control on both samples.',
    secondary:'Renormalize and rerank every map after removing cells occupied on earlier days of that month.',
    hashes:Object.fromEntries(files.map(p=>[p,sha(p)])),
  }
}
export function verify() {
  const lock=JSON.parse(readFileSync(path+'lock.json'))
  assert.deepEqual(lock,manifest())
  return lock
}
async function freeze(check) {
  const {counts,earlier}=await import('./novel-prepare.mjs')
  const {choices}=await import('./train-novel.mjs')
  const {load,pool}=await import('./novel-validate.mjs')
  const validation=pool()
  const previous=JSON.parse(readFileSync('public/data/response-model.json'))
  const {update}=await import('./novel-update.mjs')
  const {validation:confirm}=await import('./novel-check-dev.mjs')
  const {summary}=validation
  const both=k=>['first','all'].every(s=>{
    const r=summary[s][k], old=summary[s].response
    return r.log>old.log && r.hits>old.hits
  })
  const utility=k=>['first','all'].reduce((v,s)=>{
    const a=summary[s][k]
    return v+(s==='first'?2:1)*(a.log+5*a.hits/a.events)
  },0)
  // After the initial validation, require gains on both metrics for both
  // samples before optimizing the same criterion. Record both decisions.
  const pick=Object.keys(choices).filter(both).sort((a,b)=>utility(b)-utility(a))[0]
  assert.equal(pick,'edge')
  const second=confirm()
  const fitted=update('models')
  const rigid=load('models',pick,'rigid')
  const coupled=load('models',pick,'novel')
  const novel={...rigid,shape:fitted.shape}
  assert(rigid.shape.every(x=>x===0) && novel.shape.some(x=>x!==0))
  const small=earlier().filter(e=>e.mag<4.8 && e.time>=Date.UTC(2004,0)).length
  const model={through:2023,targets:previous.targets.reduce((a,b)=>a+b),smaller:small,
    trainingHistory:sha('.cache/footprint/history.csv'),choices,validation,
    pick,second,fitted,coupled,response:previous.models.response,rules:{novel,rigid,largeOnly:novel}}
  const prior=counts(2024)
  assert(prior.every(x=>Number.isInteger(x)&&x<=144))
  store('prior.bin',Uint8Array.from(prior),check)
  store('model.json',JSON.stringify(model,null,2)+'\n',check)
  store('lock.json',JSON.stringify(manifest(),null,2)+'\n',check)
  verify()
  console.log('Training and replay lock',sha(path+'lock.json'))
}
if(import.meta.main) {
  if(process.argv[2]==='freeze')await freeze(process.argv.includes('--check'))
  else verify()
}
