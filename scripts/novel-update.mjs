// A common shape update for four goals. Each gradient is evaluated
// relative to the same learned, static-shape forecast.
import { execFileSync } from 'node:child_process'
import assert from 'node:assert/strict'
import { years } from './response-prepare.mjs'
import { loadMargin,threshold } from './novel-margin.mjs'
import { compress } from './train-novel.mjs'
import { scale } from '../src/novel-geometry.ts'
const dot=(a,b)=>a.reduce((s,x,k)=>s+x*b[k],0)
const gradient=()=>new Float64Array(12)
const combine=(w,v)=>Array.from({length:12},(_,k)=>w.reduce((s,p,j)=>s+p*v[j][k],0))

// Closest point to zero in the convex hull of normalized gradients,
// using the fitted Fisher metric. Its direction is an ascent direction
// for all four smooth scores if there is a common direction.
export function consensus(g,steps) {
  const length=g.map((v,j)=>Math.sqrt(Math.max(1e-14,dot(v,steps[j]))))
  const gram=g.map((v,i)=>steps.map((w,j)=>dot(v,w)/length[i]/length[j]))
  const weights=[.25,.25,.25,.25]
  for(let i=0;i<512;i++){
    const product=gram.map(v=>dot(v,weights))
    const j=product.indexOf(Math.min(...product))
    const q=dot(weights,product), delta=q-product[j]
    if(delta<1e-10)break
    const t=Math.min(1,delta/(gram[j][j]+q-2*product[j]))
    for(let k=0;k<4;k++)weights[k]=(1-t)*weights[k]+(k===j?t:0)
  }
  const v=combine(weights.map((p,j)=>p/length[j]),steps)
  const unit=Math.sqrt(dot(weights,gram.map(row=>dot(weights,row))))
  // Choose the length from the tighter of the two likelihood optima.
  // Shrink toward no movement and bound the RMS of each patch.
  const gain=g.map(r=>dot(r,v))
  const lengthLimit=Math.max(0,.75*Math.min(gain[0],gain[1])/Math.max(1e-12,unit**2))
  let norm=0
  for(let k=0;k<12;k+=3)norm+=Math.max(Math.abs(v[k]),Math.abs(v[k+1]),Math.abs(v[k+2]))
  const multiplier=Math.min(lengthLimit,1.5/(scale*Math.max(1e-12,norm)))
  return {shape:v.map(x=>x*multiplier),weights,slopes:gain.map(x=>x*multiplier)}
}
export function update(key){
  assert(['early','models'].includes(key))
  const inputs=years.filter(y=>key==='models'||y<2016).flatMap(y=>loadMargin(y,key))
  const n=inputs.length, first=inputs.filter(r=>r.first).length
  const H=new Float64Array(144)
  const g=Array.from({length:4},gradient)
  for(const r of inputs){
    const a=1/n,b=r.first?1/first:0
    const w=threshold(r.margin)
    for(let j=0;j<12;j++){
      g[0][j]+=a*r.score[j]
      g[1][j]+=b*r.score[j]
      g[2][j]+=a*w*r.edge[j]
      g[3][j]+=b*w*r.edge[j]
      for(let k=0;k<=j;k++)
        H[j*12+k]+=.5*(a+b)*r.score[j]*r.score[k]
    }
  }
  for(let k=0;k<12;k++)H[13*k]+=.0014
  // Equalize target scales to preserve integer precision in the learner.
  const factors=g.map(x=>0.01/Math.max(1e-12,Math.hypot(...x)))
  const jobs=g.map((row,j)=>compress(H,row.map(v=>v*factors[j])))
  const fit=JSON.parse(execFileSync('research/response/target/release/response',[],{input:JSON.stringify(jobs)}))
  const steps=fit.map((row,j)=>row.slice(1).map(x=>x/factors[j]))
  return {n,first,...consensus(g,steps)}
}
if(import.meta.main)console.log(update(process.argv[2]))
