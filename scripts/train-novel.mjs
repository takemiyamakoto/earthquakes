// Fit 12 coefficients at a time. Compress the local quadratic objectives
// into paired observations preserving second moments before passing to
// the pinned Makoto affine learner. No sampling of rare positive labels.
import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { dir, training, hashes } from './novel-prepare.mjs'
import { years } from './response-prepare.mjs'
import { scale } from '../src/novel-geometry.ts'
export const choices = {
  likelihood: [0, 0],
  joint: [0.20, 1],
  balanced: [0.40, 2],
  first: [0.68, 2],
  edge: [0.40, 5],
}
const d = 12
const clip = (x,m) => Math.max(-m,Math.min(m,x))
const zeros = n=>new Float64Array(n)
export function compress(cov, target) {
  // cov = LL^T. For the paired ± columns of L the target is L^-1 times
  // the feature/gradient cross moment. 32 equal rows divide 4000 exactly.
  const l = zeros(d*d), z=zeros(d)
  for(let i=0;i<d;i++){
    for(let j=0;j<=i;j++){
      let v=cov[i*d+j]
      for(let k=0;k<j;k++) v-=l[i*d+k]*l[j*d+k]
      l[i*d+j]=i===j ? Math.sqrt(v) : v/l[j*d+j]
    }
    let u=target[i]
    for(let k=0;k<i;k++)u-=l[i*d+k]*z[k]
    z[i]=u/l[i*d+i]
    assert(Number.isFinite(z[i]))
  }
  const x=[],y=[]
  for(let i=0;i<16;i++) for(const sign of [1,-1]){
    x.push(Array.from({length:d},(_,j)=>i<d?sign*4*l[j*d+i]:0))
    y.push(i<d?sign*4*z[i]:0)
  }
  return {x,y,w:x.map(()=>1),ridge:0}
}
export function update(blocks,b,offset,intercept,mixture,cut) {
  const cov=zeros(d*d), target=zeros(d), mu=zeros(d)
  let total=0, score=0
  for(const {columns,y,fresh,near} of blocks) {
    for(let i=0,p=0;i<y.length;i++,p+=36) {
      const obs=((1-mixture)*y[i]+1.5*mixture*fresh[i])*(1+cut*near[i])
      let g=obs
      if(g<0){
        let v=intercept
        for(let k=0;k<36;k++)v+=columns[p+k]*b[k]
        g*=Math.exp(clip(v,5))
      }
      const h=.5*Math.abs(g)
      score+=g
      total+=h
      for(let j=0;j<d;j++){
        const x=columns[p+offset+j]
        if(x===0) continue
        const w=h*x
        target[j]+=g*x
        mu[j]+=w
        for(let k=0;k<=j;k++)cov[j*d+k]+=w*columns[p+offset+k]
      }
    }
  }
  for(let j=0;j<d;j++)mu[j]/=total
  const ridge = offset===24 ? .0014 : .0007
  for(let j=0;j<d;j++){
    target[j]=(target[j]-score*mu[j])/total-ridge*b[j+offset]
    for(let k=0;k<=j;k++)cov[j*d+k]=cov[j*d+k]/total-mu[j]*mu[k]+(k===j?ridge:0)
  }
  const job=compress(cov,target)
  const [answer]=JSON.parse(execFileSync('research/response/target/release/response',[],{input:JSON.stringify([job])}))
  const beta=b.slice()
  for(let k=0;k<d;k++)beta[offset+k]+= .74*clip(answer[k+1],1)
  if(offset===24){
    // Bound every patch RMS by 1.5 times its own length unit, even when
    // all four proposals point along the same displacement.
    let norm=0
    for(let k=24;k<36;k+=3)norm+=Math.max(Math.abs(beta[k]),Math.abs(beta[k+1]),Math.abs(beta[k+2]))
    const shrink=Math.min(1,1.5/(scale*norm))
    for(let k=24;k<36;k++) beta[k]*=shrink
  }
  let level=intercept+.74*score/total
  for(let k=0;k<d;k++)level-=(beta[offset+k]-b[offset+k])*mu[k]
  return [beta,level]
}
export function learn(key,name,arm) {
  const [mix,cut]=choices[name]
  const blocks=years.filter(y=>key==='models'||y<2016).map(y=>training(y,key))
  assert(['models','early'].includes(key) && ['novel','rigid'].includes(arm))
  let b=zeros(36), intercept=0
  for(let j=0;j<5;j++){
    for(const offset of arm==='novel'?[12,0,24]:[12,0]){
      ;[b,intercept]=update(blocks,b,offset,intercept,mix,cut)
    }
    console.log(key,name,arm,j,intercept.toFixed(6),Array.from(b.slice(24),x=>x.toFixed(3)).join(' '))
  }
  const rule={history:Array.from(b.slice(0,12)),activity:Array.from(b.slice(12,24)),shape:Array.from(b.slice(24))}
  writeFileSync(dir+[key,name,arm].join('-')+'.json', JSON.stringify({rule,code:hashes(['scripts/train-novel.mjs']),inputs:blocks[0].code}))
}
if(import.meta.main) learn(...process.argv.slice(2))
