// Reproduce the published development path. All training inputs end in
// December 2023. Never regenerate historical results during a site build.
import { spawn } from 'node:child_process'
import { years } from './response-prepare.mjs'
import { choices } from './train-novel.mjs'

function run([file, ...args]) {
  return new Promise((resolve, reject) => {
    const child = spawn(process.execPath, ['scripts/' + file + '.mjs', ...args.map(String)], {
      stdio: 'inherit',
    })
    child.once('error', reject)
    child.once('exit', (code) => (code === 0 ? resolve() : reject(Error(file + ' failed (' + code + ')'))))
  })
}
async function stage(jobs) {
  const work = async () => {
    while (jobs.length) await run(jobs.shift())
  }
  await Promise.all([work(), work()])
}

const valid = years.slice(6)
await run(['response-prepare'])
await stage([
  ['novel-prepare', 'early'],
  ['novel-prepare', 'models'],
])
await stage(Object.keys(choices).map((name) => ['train-novel', 'early', name, 'novel']))
await stage(valid.map((year) => ['novel-validate', year]))
await run(['novel-validate', 'pool'])
await stage([
  ['train-novel', 'early', 'edge', 'rigid'],
  ['train-novel', 'models', 'edge', 'rigid'],
  ['train-novel', 'models', 'edge', 'novel'],
])
await stage(['early', 'models'].flatMap((key) => years.map((year) => ['novel-margin', key, year])))
await stage(valid.map((year) => ['novel-check-dev', year]))
await run(['novel-lock', 'freeze', '--check'])
