// Check the pre-issue snapshots before a rebuild. Scoring the saved maps
// is independent of these large, ignored inputs.
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'

const design = JSON.parse(readFileSync(new URL('../research/robust/design.json', import.meta.url)))
const wanted = ['history.csv', 'geometry.csv', ...Array.from({ length: 13 }, (_, i) => 'direct/' + (2000 + 2*i) + '.json')]
for (const name of wanted) {
  const input = readFileSync(new URL('../.cache/footprint/' + name, import.meta.url))
  const digest = createHash('sha256').update(input).digest('hex')
  if (digest !== design.trainingFiles[name]) throw new Error('Training inputs changed in ' + name)
}
console.log('Verified both historical archives and 13 rolling forecast packets.')
