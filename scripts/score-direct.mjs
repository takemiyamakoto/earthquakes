// Score one already trained volume against five fixed comparison maps.
//     node scripts/score-direct.mjs
// No model selection happens here. The second map in each pair occupies
// the "history" fields of the shared location scorer.
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { Cells } from '../src/outlook.ts'
import { scoreFootprint } from './score-footprint.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')

export function scoreDirect({ model, volume, maps, previous, previousScore, original, originalScore, catalog }) {
  const settings = JSON.parse(model)
  const { bands, area, issue, through, minimum, trainingThrough, validationThrough } = settings
  if (
    bands !== 240 ||
    area !== 0.05 ||
    issue !== 2024 ||
    through !== 2025 ||
    minimum !== 4.8 ||
    trainingThrough !== 2015 ||
    validationThrough !== 2023
  )
    throw new Error('Unexpected direct forecast grid, time split or target')

  const { fit, patches } = JSON.parse(volume)
  if (
    fit?.years?.length !== 2 ||
    fit.years[0] !== 1973 ||
    fit.years[1] !== validationThrough ||
    !Number.isInteger(fit.events) ||
    fit.events <= 0 ||
    !Array.isArray(patches) ||
    !patches.length
  )
    throw new Error('Unexpected direct volume or fitting window')

  const n = new Cells(bands).n
  const width = 4 * n
  if (maps.length !== 3 * width || previous.length !== 3 * width || original.length !== 2 * width)
    throw new Error('Incomplete direct or reference maps')
  const trained = maps.subarray(0, width)
  const control = maps.subarray(width, 2 * width)
  const initial = maps.subarray(2 * width)
  const earlier = previous.subarray(0, width)
  const history = previous.subarray(width, 2 * width)
  const earlierControl = previous.subarray(2 * width)

  // Check the exact byte order of all published comparisons as well as the
  // complete binaries, so the depth control and the history map cannot swap.
  if (sha(previous) !== previousScore.mapsSha256 || !history.equals(original.subarray(width)))
    throw new Error('Discovery maps or history baseline changed')
  const catalogSha256 = sha(catalog)
  for (const [score, bytes] of [
    [originalScore, original],
    [previousScore.againstHistory, Buffer.concat([earlier, history])],
    [previousScore.againstOriginal, Buffer.concat([earlier, original.subarray(0, width)])],
    [previousScore.againstConstantDepth, Buffer.concat([earlier, earlierControl])],
    [previousScore.constantAgainstHistory, Buffer.concat([earlierControl, history])],
  ]) {
    if (
      score?.mapSha256 !== sha(bytes) ||
      score.bands !== bands ||
      score.area !== area ||
      score.cells !== n ||
      score.selected !== Math.ceil(area * n)
    )
      throw new Error('Published baseline map or selection changed')
    if (score.catalogSha256 !== catalogSha256) throw new Error('Unmatched evaluation catalog')
  }

  const compare = (other) => scoreFootprint(settings, Buffer.concat([trained, other]), catalog, true)
  return {
    mapsSha256: sha(maps),
    modelSha256: sha(model),
    volumeSha256: sha(volume),
    againstHistory: compare(history),
    againstConstantDepth: compare(control),
    againstPreviousDepth: compare(earlierControl),
    againstPrevious: compare(earlier),
    againstInitial: compare(initial),
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const at = (name) => new URL('../public/data/' + name, import.meta.url)
  const read = (name) => readFileSync(at(name))
  const result = scoreDirect({
    model: read('direct-model.json'),
    volume: read('direct-volume.json'),
    maps: read('direct.bin'),
    previous: read('discovery.bin'),
    previousScore: JSON.parse(read('discovery-score.json')),
    original: read('footprint.bin'),
    originalScore: JSON.parse(read('footprint-score.json')),
    catalog: readFileSync(new URL('../data/catalog.csv', import.meta.url)),
  })
  writeFileSync(at('direct-score.json'), JSON.stringify(result, null, 2) + '\n')
}
