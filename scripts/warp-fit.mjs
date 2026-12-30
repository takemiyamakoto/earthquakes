// Rebuild every sample and all validation summaries, so cached inputs
// from an earlier experiment cannot be mixed into a run.
import { spawn } from 'node:child_process'
import { years } from './warp-prefix.mjs'
import { rules } from './train-warp.mjs'
function run(name, ...args) {
  return new Promise((resolve, reject) => {
    const child = spawn(process.execPath, ['scripts/' + name + '.mjs', ...args.map(String)], {
      stdio: 'inherit',
    })
    child.once('error', reject)
    child.once('exit', (status) =>
      status === 0 ? resolve() : reject(Error(name + ' failed (' + status + ')')),
    )
  })
}
async function stage(jobs) {
  async function worker() {
    while (jobs.length) await run(...jobs.shift())
  }
  await Promise.all([worker(), worker()])
}

await run('gate-lock')
await run('warp-prior')
const keys = ['early', 'models']
await stage(keys.flatMap((key) => years.map((y) => ['warp-prefix', key, y])))
await stage(years.map((y) => ['warp-design', y]))
await stage(
  keys.flatMap((key) =>
    years.filter((y) => key === 'models' || y < 2022).map((y) => ['warp-moments', key, y]),
  ),
)
await stage(keys.map((key) => ['train-warp', key]))
await stage(rules('early').map((_, i) => ['warp-validate', i]))
await run('warp-validate', 'pool')
await run('warp-lock', 'freeze', '--check')
