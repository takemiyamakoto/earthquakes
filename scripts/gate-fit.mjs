// Rebuild every sample and all validation summaries, so cached inputs
// from an earlier experiment cannot be mixed into a run.
import { spawn } from 'node:child_process'
import { trainYears } from './gate-data.mjs'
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

await run('support-lock')
await run('gate-quality')
const keys = ['early', 'models']
await stage(keys.flatMap((key) => trainYears(key).map((year) => ['gate-data', key, year])))
await stage(keys.flatMap((key) => [0, 16].map((tilt) => ['train-gate', key, tilt])))
await stage(keys.map((key) => ['train-gate', key, 'boundary']))
await run('gate-validate')
await run('gate-lock', 'freeze', '--check')
