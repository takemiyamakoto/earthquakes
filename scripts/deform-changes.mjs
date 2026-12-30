// Descriptive audit of the archived daily issues only. No output files.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { evolvingReplay, movement } from '../src/deform.ts'
import { reports, day } from '../src/feed.ts'
import { firstIssue, mask } from '../src/learning.ts'
import { endOfArchive } from '../src/learning-data.ts'
import { Cells } from '../src/outlook.ts'

const read = (name) => readFileSync(new URL('../' + name, import.meta.url))
const saved = JSON.parse(read('public/data/deform-score.json'))
const cells = new Cells(240)
const raw = read('public/data/stable.bin')
const block = (j) => Float32Array.from({ length: cells.n }, (_, i) => raw.readFloatLE((j * cells.n + i) * 4))
const seeds = { stable: block(0), muted: block(3) }
const fit = JSON.parse(read('public/data/direct-volume.json'))
const archive = ['data/catalog.csv', 'data/confirm-2026.csv']
  .flatMap((file) => reports(read(file).toString()))
  .map(({ id, lat, lon, time, mag }) => ({ id, lat, lon, time: Math.round(time * day), mag }))
const history = archive.filter((e) => e.time < firstIssue)
const observations = archive.filter((e) => e.time >= firstIssue)
const controls = ['local', 'learning']
const models = ['flex', ...controls]
const tally = () => ({ events: 0, local: 0, learning: 0 })
const period = () => ({ flips: [], first: tally(), repeats: tally() })
const result = { replay: period(), extension: period() }
const seen = new Set()

function ranks(map, cell) {
  let rank = 1
  for (let i = 0; i < map.length; i++) if (map[i] > map[cell] || (map[i] === map[cell] && i < cell)) rank++
  return { rank, p: map[cell], cutoffP: map.toSorted()[map.length - saved.selected] }
}

const replay = evolvingReplay(cells, seeds, fit, history, observations, endOfArchive, (f) => {
  const issue = new Date(f.time).toISOString().slice(0, 10)
  const out = issue < '2026' ? result.replay : result.extension
  const maps = Object.fromEntries(models.map((k) => [k, f.issue[k].map()]))
  const hits = Object.fromEntries(models.map((k) => [k, mask(maps[k])]))
  for (const [cell, events] of Map.groupBy(f.events, (_, j) => f.cells[j])) {
    const key = issue.slice(0, 7) + '/' + cell
    const ratios = Object.fromEntries(controls.map((k) => [k, maps.flex[cell] / maps[k][cell]]))
    for (const e of events) {
      const group = seen.has(key) ? out.repeats : out.first
      seen.add(key)
      group.events++
      for (const k of controls) group[k] += Math.log(ratios[k])
    }
    if (controls.every((k) => hits.flex[cell] === hits[k][cell])) continue
    const scores = Object.fromEntries(models.map((k) => [k, ranks(maps[k], cell)]))
    for (const k of models) assert.equal(scores[k].rank <= saved.selected, Boolean(hits[k][cell]))
    out.flips.push({ issue, cell, events, scores, flexOver: ratios })
  }
})
for (const [period, { flips, first, repeats }] of Object.entries(result)) {
  const { all, comparisons } = saved[period]
  assert.equal(first.events, saved[period].first.events)
  assert.equal(first.events + repeats.events, all.events)
  for (const k of controls) {
    const hit = (row, arm) => Number(row.scores[arm].rank <= saved.selected)
    for (const [label, sign] of [
      ['gained', 1],
      ['lost', -1],
    ]) {
      const n = flips
        .filter((row) => hit(row, 'flex') - hit(row, k) === sign)
        .reduce((s, row) => s + row.events.length, 0)
      assert.equal(n, comparisons[k][label])
    }
    assert(Math.abs(first[k] + repeats[k] - all.events * (all.flex.log - all[k].log)) < 1e-8)
  }
}
const { theta } = replay.geometry(endOfArchive)
const rms = fit.patches.map((p, i) => movement(p, theta, i))
const peakKm = Math.max(...rms)
const patch = rms.indexOf(peakKm)
console.log(
  JSON.stringify(
    {
      selected: saved.selected,
      geometry: {
        end: saved.endExclusive,
        patches: rms.length,
        atLeast1km: rms.filter((x) => x >= 1).length,
        peakKm,
        patch,
        origin: fit.patches[patch].origin,
      },
      // first and repeats give sums of log(flex / control) by cell-month.
      ...result,
    },
    null,
    2,
  ),
)
