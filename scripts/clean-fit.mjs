// Refit both studies and verify their published bytes. Requires the same
// earlier prefix inputs as the adaptive field. No test-score execution.
import { spawn } from 'node:child_process'
import { years } from './response-prepare.mjs'

function run(file, ...args) {
  return new Promise((resolve, reject) => {
    const child = spawn(process.execPath, ['scripts/' + file + '.mjs', ...args.map(String)], {
      stdio: 'inherit',
    })
    child.once('error', reject)
    child.once('exit', (code) => (code === 0 ? resolve() : reject(Error(file + ' failed (' + code + ')'))))
  })
}
async function stage(jobs) {
  async function worker() {
    while (jobs.length) await run(...jobs.shift())
  }
  await Promise.all([worker(), worker()])
}
const validation = years.filter((y) => y >= 2016)
await run('response-prepare')
for (const key of ['early', 'models']) {
  // Recreate the starting joint rule without running any 2024–25 scorer.
  await run('novel-prepare', key)
  await run('train-novel', key, 'edge', 'novel')
  await stage(years.map((year) => ['clean-prefix', key, year]))
  await stage(years.filter((y) => key === 'models' || y < 2016).map((year) => ['clean-sample', key, year]))
}
const { plans } = await import('./train-clean.mjs')
await stage(Object.keys(plans).map((name) => ['train-clean', 'early', name]))
await stage(validation.map((year) => ['clean-validate', year]))
const { pool } = await import('./clean-validate.mjs')
await run('train-clean', 'models', pool().pick)
await run('clean-lock', 'freeze', '--check')
await run('clean-interactions', 'train')
await stage(validation.map((year) => ['clean-interactions', year]))
await run('clean-interactions', 'models')
await run('score-interactions', 'freeze', '--check')
