// Compare the browser's first-week forecast with the frozen Rust code.
//
//   node scripts/check-first-week.mjs <files> <issues> [sample.json]
//
// Both folders come from research/first-week. The first holds what the website
// reads, the second forecasts by the frozen code. Counts are compared before
// the level correction, which the browser keeps as it was at the end of the
// record. `sample.json` receives a few of the frozen counts for the tests.
import { readFile, writeFile } from 'node:fs/promises'
import { reports } from '../src/feed.ts'
import { FirstWeek } from '../src/first-week.ts'

const [files, issues, sample] = process.argv.slice(2)
const bytes = (path) => readFile(path).then((b) => new Uint8Array(b.buffer, b.byteOffset, b.length))
const text = (path) => readFile(path, 'utf8')
let clock = performance.now()
const lap = () => {
  const now = performance.now()
  const s = ((now - clock) / 1000).toFixed(1) + ' s'
  clock = now
  return s
}
const model = JSON.parse(await text(files + '/first-week.json'))
const engine = new FirstWeek(model, await bytes(files + '/first-week.bin'))
// Issues after the end of the stored record need what struck since.
const later = async (path) => reports(await text(path)).filter((e) => e.time >= model.through)
engine.tell([...engine.later, ...(await later('research/soon/2027/small.csv')), ...(await later('data/confirm-2026.csv'))])
const kept = []
console.log('read in ' + lap())
for (const { days } of model.horizons) {
  engine.add(days, await bytes(`${files}/first-week-${days}.bin`))
  console.log(`${days} days prepared in ${lap()}`)
  const about = JSON.parse(await text(`${issues}/${days}.json`))
  const all = await readFile(`${issues}/${days}.bin`)
  const wanted = new Float32Array(all.buffer.slice(all.byteOffset, all.byteOffset + all.length))
  const n = engine.cells.n
  for (const [i, start] of about.starts.entries()) {
    clock = performance.now()
    const made = engine.at(start, days)
    const took = lap()
    const level = model.horizons.find((h) => h.days === days).level
    const want = wanted.subarray(2 * i * n, (2 * i + 1) * n)
    let [a, b, apart, worst] = [0, 0, 0, 0]
    if (!i) {
      const order = Array.from(want.keys()).sort((p, q) => want[q] - want[p])
      const cells = [...order.slice(0, 60), ...order.filter((_, k) => k >= 60 && k % 1500 === 0)]
      kept.push({ days, issue: start, total: want.reduce((p, q) => p + q, 0), cells: cells.map((c) => [c, +want[c].toPrecision(6)]) })
    }
    const ratios = []
    for (let c = 0; c < n; c++) {
      const [x, y] = [made.rate[c] / level, want[c]]
      a += x
      b += y
      apart += Math.abs(x - y)
      ratios.push([Math.abs(Math.log(x / y)), y])
    }
    ratios.sort((p, q) => p[0] - q[0])
    // How far apart cells are where nearly all expected earthquakes lie.
    let sum = 0
    for (const [r, y] of ratios) if ((sum += y) < 0.99 * b) worst = r
    console.log(`  day ${start}: ${a.toFixed(4)} expected, ${b.toFixed(4)} in Rust. ${((100 * apart) / b).toFixed(3)}% lies elsewhere. 99% of it is within ${(100 * worst).toFixed(2)}%. ${took}`)
  }
}
if (sample) await writeFile(sample, JSON.stringify(kept) + '\n')
