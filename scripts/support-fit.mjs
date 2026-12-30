// Rebuild every sample and all validation summaries, so cached inputs
// from an earlier experiment cannot be mixed into a run.
import { spawn } from 'node:child_process'
import { years } from './response-prepare.mjs'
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
const recent = years.filter((y) => y >= 2016)
await run('clean-lock', 'freeze', '--check')
await run('score-interactions', 'freeze', '--check')
await stage(
  ['early', 'models'].flatMap((key) =>
    years.filter((y) => key === 'models' || y < 2016).map((year) => ['support-sample', key, year]),
  ),
)
await stage(['early', 'models'].flatMap((key) => [0, 20].map((tilt) => ['train-support', key, tilt])))
await stage(recent.map((year) => ['support-validate', year]))
await run('support-validate', 'pool')
await stage(
  ['early', 'models'].flatMap((key) =>
    recent.filter((y) => key === 'models' || y < 2022).map((year) => ['support-exposure', key, year]),
  ),
)
await run('train-shift')
await run('support-lock', 'freeze', '--check')
