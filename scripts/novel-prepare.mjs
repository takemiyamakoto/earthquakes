import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { serialize, deserialize } from 'node:v8'
import { createHash } from 'node:crypto'
import assert from 'node:assert/strict'
import { design, width, occupancy } from '../src/novel.ts'
import { Cells } from '../src/outlook.ts'
import { day } from '../src/feed.ts'
import { prefix, years } from './response-prepare.mjs'
import { loadPrefix } from './response-inputs.mjs'

export const dir = '.cache/footprint/novel/'
const cells = new Cells(240)
const previous = JSON.parse(readFileSync('public/data/response-model.json'))
export const digest = path => createHash('sha256').update(readFileSync(path)).digest('hex')
export const inputs = [
  'src/novel.ts','src/novel-geometry.ts','scripts/novel-prepare.mjs','public/data/response-model.json',
  '.cache/footprint/history.csv',
]
export const hashes = paths => Object.fromEntries(paths.map(k => [k,digest(k)]))
const code = hashes(inputs)
let catalog
export function earlier() {
  if (catalog) return catalog
  catalog = []
  for (const line of readFileSync(inputs.at(-1),'utf8').trim().split(/\r?\n/).slice(1)) {
    const [date, lat, lon,, mag, id] = line.split(',')
    const time = Date.parse(date)
    assert(Number.isFinite(time) && time < Date.UTC(2024,0))
    if (time < Date.UTC(1990,0)) continue
    const f = +mag < 4.8 ? Math.fround : Number
    catalog.push({id,time,lat:f(+lat),lon:f(+lon),mag:f(+mag)})
  }
  catalog.sort((a,b)=>a.time-b.time || a.id.localeCompare(b.id))
  return catalog
}

export function counts(year) {
  return occupancy(cells, earlier(), Date.UTC(year-12,0), Date.UTC(year,0))
}
export function build(year, key) {
  const data = prefix(year)
  const {fit, digests} = loadPrefix(year)
  for (const [name,digest] of Object.entries(digests)) {
    assert.equal(previous.trainingFiles[name], digest)
    assert.equal(data.digests[name], digest)
  }
  const events = earlier().filter(e=>e.time >= data.start - 365*day && e.time < data.end)
  const heads = previous[key].response
  return design(cells,fit,data,counts(year),events,heads)
}
// Systematic samples from a mix of the forecast and a distribution
// concentrated near the quiet cutoff. Importance weights undo the mix.
function train(year, key) {
  const model = build(year, key)
  const {n, background: base, days} = model
  const count = 320
  const limit = base.toSorted()[n-Math.ceil(.05*n)]
  const surround = Float64Array.from(base,v=>Math.exp(-Math.abs(Math.log(v/limit))))
  const total = p => p.reduce((a,b)=>a+b,0)
  const norm = total(surround)
  const q = Float64Array.from(base,(v,i)=> .3*v/7 + .25*surround[i]/norm)
  const samples = (days.length-1)*count + days.reduce((a,b)=>a+b.observed.length,0)
  const columns = new Float32Array(samples*width)
  const y = new Float64Array(samples), fresh = y.slice(), weight = y.slice(), near = y.slice()
  const x = new Float64Array(width)
  let j=0, seed=year
  for(let t=0;t<days.length-1;t++) {
    const f = model.frame(t)
    if(!f.observed.length) continue
    const seen = new Set(f.seen)
    const size = total(f.r)
    const add = i => {
      f.features(i,x)
      columns.set(x,j*width)
      near[j] = Math.exp(-Math.abs(Math.log(f.r[i]/limit)))
    }
    const first=j
    let nf=0
    for(const i of f.observed) {
      add(i)
      y[j]=1
      if(!seen.has(i)){ fresh[j]=1; nf++ }
      seen.add(i)
      j++
    }
    seed=(Math.imul(1664525,seed)+1013904223)>>>0
    let target=seed/2**32/count, cumulative=0
    for(let i=0;i<n;i++){
      const p=f.r[i]/size, prob=q[i]+.45*p
      cumulative+=prob
      while(target<cumulative){
        add(i)
        weight[j]=p/prob/count
        y[j]=-weight[j]*f.observed.length
        fresh[j]=-weight[j]*nf
        target+=1/count
        j++
      }
    }
    assert.equal(j-first,count+f.observed.length)
  }
  const result={year,key,code,columns:columns.slice(0,j*width),y:y.slice(0,j),fresh:fresh.slice(0,j),near:near.slice(0,j)}
  writeFileSync(dir+key+'-'+year+'.train',serialize(result))
  console.log(year,key,j,new Date().toISOString())
}
export function training(year,key){
  const data=deserialize(readFileSync(dir+key+'-'+year+'.train'))
  assert.deepEqual(data.code,code)
  return data
}
if(import.meta.main){
  mkdirSync(dir,{recursive:true})
  const key=process.argv[2]
  assert(['early','models'].includes(key))
  for(const year of years) if((key==='models'||year<2016) && (!process.argv[3] || process.argv.slice(3).includes(String(year))))train(year,key)
}
