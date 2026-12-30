// Event-level accounting for the archived 2024–25 daily comparison.
// No optimizer or new catalog data. Verify every arm against its public scores.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { responseReplays } from '../src/response.ts'
import { day, reports } from '../src/feed.ts'
import { firstIssue, Activity, initial, mask } from '../src/learning.ts'
import { spatialKernel } from '../src/learning-geometry.ts'
import { Cells } from '../src/outlook.ts'

const url = (p) => new URL('../' + p, import.meta.url)
const read = (p) => readFileSync(url(p))
const json = (p) => JSON.parse(read(p))
const sha = (x) => createHash('sha256').update(x).digest('hex')
const saved = json('public/data/response-score.json')
for (const [path, hash] of Object.entries({ ...saved.inputsSha256, ...saved.codeSha256 }))
  assert.equal(sha(read(path)), hash, path)
const cells = new Cells(240),
  end = Date.UTC(2025, 11, 31) + day
const block = (name, j) => {
  const bytes = read('public/data/' + name + '.bin')
  return Float32Array.from({ length: cells.n }, (_, i) => bytes.readFloatLE((j * cells.n + i) * 4))
}
const csv = read('data/catalog.csv').toString()
const ten = new Set(
  csv
    .trim()
    .split(/\r?\n/)
    .slice(1)
    .filter((r) => +r.split(',', 6)[4] === 10)
    .map((r) => r.split(',')[0]),
)
const archive = reports(csv)
const place = new Map(archive.map((e) => [e.id, e.place]))
const rows = archive.map(({ id, time, lat, lon, mag }) => ({
  id,
  time: Math.round(time * day),
  lat,
  lon,
  mag,
}))
rows.sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
const prior = rows.filter((e) => e.time < firstIssue),
  events = rows.filter((e) => e.time >= firstIssue)
assert(events.every((e) => e.time < end))
assert.equal(events.length, saved.replay.all.events)
const create = responseReplays(
  cells,
  Float64Array.from(block('frontier', 3)),
  json('public/data/discovery-volume.json'),
  prior,
  events,
  end,
  json('public/data/response-model.json'),
)
const controls = ['plain', 'isotropic', 'constant', 'frozen']
const names = ['response', ...controls]
const record = (f, keys = names) => Object.fromEntries(keys.map((k) => [k, f(k)]))
const forecasts = record(
  (k) => create(k),
  names.filter((k) => k !== 'constant'),
)
const activity = new Activity(
  cells,
  { stable: block('stable', 0), muted: block('stable', 3) },
  prior,
  spatialKernel(cells, json('public/data/direct-volume.json')),
)
const scratch = Array.from({ length: 4 }, () => new Float64Array(cells.n))
const changes = record(() => [], controls)
const totals = record(() => ({ hits: 0, log: 0 }))
// Round only the reported effects. Hit status, rankings and verification use full precision.
const percent = (a, b) => Number((100 * (a / b - 1)).toFixed(8))
function position(map, area, i) {
  let rank = 1,
    cutoff = Infinity
  for (let j = 0; j < map.length; j++) {
    if (map[j] > map[i] || (map[j] === map[i] && j < i)) rank++
    if (area[j] && map[j] < cutoff) cutoff = map[j]
  }
  assert.equal(rank <= saved.selected, Boolean(area[i]))
  return { p: map[i], rank, cutoff }
}

for (const [time, batch] of Map.groupBy(events, (e) => Math.floor(e.time / day) * day)) {
  const fixed = activity.fields(time, scratch)('constant', initial())
  const maps = record((k) => (k === 'constant' ? fixed.map() : forecasts[k].map(time)))
  const hit = record((k) => mask(maps[k]))
  for (const { lat, lon, mag, id } of batch) {
    const i = cells.index(lat, lon)
    for (const k of names) {
      totals[k].hits += hit[k][i]
      totals[k].log += Math.log(maps[k][i])
    }
    const flipped = controls.filter((k) => hit.response[i] !== hit[k][i])
    if (!flipped.length) continue
    const score = record((k) => position(maps[k], hit[k], i))
    const a = score.response
    const background = record((k) =>
      k === 'constant' ? 1 - fixed.shares.fast - fixed.shares.slow : forecasts[k].detail(time).background,
    )
    for (const k of flipped) {
      const b = score[k]
      const row = {
        issue: new Date(time).toISOString().slice(0, 10),
        cell: i,
        id,
        lat,
        lon,
        mag,
        place: place.get(id),
        ten: ten.has(id),
        change: hit.response[i] ? 'gained' : 'lost',
        rank: a.rank,
        otherRank: b.rank,
        frozenRank: score.frozen.rank,
        logRatio: Number(Math.log(a.p / b.p).toFixed(10)),
        percent: percent(a.p, b.p),
        cutoffPercent: percent(a.cutoff, b.cutoff),
        shapePercent: percent(a.p, score.frozen.p),
        relativePercent: percent(a.p / background.response, b.p / background[k]),
        relativeCutoffPercent: percent(a.cutoff / background.response, b.cutoff / background[k]),
      }
      changes[k].push(row)
      if (k === 'plain' || k === 'isotropic')
        console.log(
          k,
          row.issue,
          row.id,
          row.place,
          row.otherRank,
          row.frozenRank,
          row.rank,
          row.ten,
          row.percent,
          row.cutoffPercent,
          row.shapePercent,
          row.relativePercent,
          row.relativeCutoffPercent,
        )
    }
  }
  for (const e of batch) activity.add(e)
}
for (const k of names) {
  assert.equal(totals[k].hits, saved.replay.all[k].hits, k)
  assert(Math.abs(totals[k].log / events.length - saved.replay.all[k].log) < 1e-10, k)
}
for (const k of controls) {
  for (const change of ['gained', 'lost'])
    assert.equal(changes[k].filter((r) => r.change === change).length, saved.replay.comparisons[k][change], k)
}
const out = {
  scoresSha256: sha(read('public/data/response-score.json')),
  selected: saved.selected,
  note: 'Changes compare Response to the named control. Percent and logRatio refer to observed cell probability. Cutoff is the final selected cell probability. Relative values divide both maps by their own background share to remove global scaling. Shape percent compares Response with its own deformation disabled. The ten flag marks reports at exactly 10 km and only enters this audit.',
  ...changes,
}
const file = 'public/data/response-gains.json',
  body = JSON.stringify(out, null, 2) + '\n'
if (process.argv[2] === '--check') assert.equal(read(file).toString(), body, 'Event-level replay changed')
else writeFileSync(url(file), body)
console.log(
  'Reconciled',
  record((k) => changes[k].length, controls),
)
