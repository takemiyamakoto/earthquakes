// Build reusable training arrays. The only allowed observations end in 2023.
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync, mkdirSync, renameSync } from 'node:fs'
import { serialize, deserialize } from 'node:v8'
import { loadPrefix } from './response-inputs.mjs'
import { prepare } from '../src/response.ts'
import { Cells } from '../src/outlook.ts'

export const years = Array.from({ length: 10 }, (_, i) => 2004 + i * 2)
const root = '.cache/footprint/response/'
export const digest = (path) => createHash('sha256').update(readFileSync(path)).digest('hex')
export const files = [
  'src/response.ts',
  'src/response-geometry.ts',
  'src/outlook.ts',
  'src/catalog.ts',
  'src/patches.ts',
  'src/learning.ts',
  'src/learning-data.ts',
  'src/feed.ts',
  'scripts/response-inputs.mjs',
  'scripts/response-prepare.mjs',
]
const key = files.map(digest).join('')
function build(year) {
  const { fit, base, history, events, digests } = loadPrefix(year)
  const { sources, days, background, start, end } = prepare(
    new Cells(240),
    base,
    fit,
    history,
    events,
    Date.UTC(year, 0),
    Date.UTC(year + 2, 0),
  )
  const path = root + year + '.bin'
  mkdirSync(root, { recursive: true })
  writeFileSync(path + '.tmp', serialize({ sources, days, background, start, end, digests, key }))
  renameSync(path + '.tmp', path)
  console.log(year, events.length, sources.length)
}
export function prefix(year) {
  if (!years.includes(year)) throw Error('Invalid training year')
  const data = deserialize(readFileSync(root + year + '.bin'))
  if (data.key !== key || data.start !== Date.UTC(year, 0) || data.end !== Date.UTC(year + 2, 0))
    throw Error('Stale prefix ' + year)
  return data
}
if (import.meta.main)
  for (const year of process.argv.length > 2 ? process.argv.slice(2).map(Number) : years) build(year)
