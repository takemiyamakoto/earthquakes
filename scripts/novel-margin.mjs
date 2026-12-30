// Estimate the derivative of both scores around the retrained static-shape
// forecast. One record for every target, with full-grid daily normalizers.
import assert from 'node:assert/strict'
import { readFileSync,writeFileSync } from 'node:fs'
import { build,dir,hashes } from './novel-prepare.mjs'
import { load } from './novel-validate.mjs'
import { mask } from '../src/learning.ts'
import { width } from '../src/novel.ts'
import { scale } from '../src/novel-geometry.ts'
import { serialize,deserialize } from 'node:v8'

const temp=.25
const code=hashes(['scripts/novel-margin.mjs'])
const path=(year,key)=>dir+'margin-'+key+'-'+year+'.bin'
export function threshold(margin){
  const q=Math.exp(-Math.abs(margin)/temp)
  return q/(temp*(1+q)**2)
}
function collect(year,key) {
  const rule=load(key,'edge','rigid')
  const b=Float64Array.from([...rule.history,...rule.activity])
  const {n,frame,days}=build(year,key)
  const p=new Float64Array(n), x=new Float64Array(width)
  const samples=[]
  for(let t=0;t<days.length-1;t++){
    const f=frame(t)
    if(!f.observed.length)continue
    let sum=0
    for(let i=0;i<n;i++){
      f.features(i,x)
      let score=0
      for(let j=0;j<b.length;j++)score+=x[j]*b[j]
      sum+=p[i]=f.r[i]*Math.exp(Math.min(5,Math.max(-5,score)))
    }
    const area=mask(p)
    let cut=Infinity
    for(let i=0;i<n;i++)if(area[i]&&p[i]<cut)cut=p[i]
    const mean=new Float64Array(12), boundary=new Float64Array(12)
    let norm=0
    for(let i=0;i<n;i++){
      const v=p[i]/sum
      const q=(p[i]/cut)**4
      const w=q/(temp*(1+q)**2)
      norm+=w
      for(let j=0;j<4;j++){
        const col=f.directions[j].projected
        for(let k=0;k<3;k++){
          const val=col[3*i+k]*scale
          mean[3*j+k]+=v*val
          boundary[3*j+k]+=w*val
        }
      }
    }
    for(let k=0;k<12;k++)boundary[k]/=norm
    const observed=new Set(f.seen)
    for(const i of f.observed){
      f.features(i,x)
      samples.push({first:!observed.has(i),margin:Math.log(p[i]/cut),log:Math.log(p[i]/sum),hit:area[i],
        score:mean.map((v,j)=>x[j+24]-v),edge:boundary.map((v,j)=>x[j+24]-v)})
      observed.add(i)
    }
    if(t%250===0)console.log(year,t,new Date().toISOString())
  }
  writeFileSync(path(year,key),serialize({samples,rule,code}))
}
export function loadMargin(year,key) {
  const r=deserialize(readFileSync(path(year,key)))
  assert.deepEqual(r.rule,load(key,'edge','rigid'))
  assert.deepEqual(r.code,code)
  return r.samples
}
if(import.meta.main)for(const y of process.argv.slice(3))collect(+y,process.argv[2])
