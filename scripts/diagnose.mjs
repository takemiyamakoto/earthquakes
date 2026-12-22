// Two questions about the first model. Why did one group near Kamchatka carry
// its positive spatial result? And do its crossings follow default depths?
//
//     node scripts/diagnose.mjs
//
// Every spatial comparison refits both models on 2021-2023 and scores 2024-2025 with
// the same cells, counts and early geometry as occurrence.mjs. The period had
// already been inspected, so this explains an old result; it tests nothing new.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { R, dot, months, parseCatalog, prepare, route, xyz } from '../src/catalog.ts'
import { crossings, featuresAt } from '../src/manifolds.ts'
import { calendar, fit, grid, spatialTerms } from './occurrence.mjs'

const path = (file) => new URL('../' + file, import.meta.url)
const read = (file) => readFileSync(path(file), 'utf8')
const sum = (xs) => xs.reduce((a, b) => a + b, 0)
const round = (x) => Number(x.toFixed(6))
const calibration = 72,
  holdout = 108

const events = parseCatalog(read('data/catalog.csv'), [])
const nodes = JSON.parse(read('public/data/early.json')).nodes
const level = prepare(nodes)[2]
const layout = grid()
const cells = calendar(events).map((cell) => ({ ...cell, field: featuresAt(level, cell.point) }))
const groupOf = cells.map((c) => route(c.point, nodes)[2].id)
const count = (cell, from, to) => sum(cell.own.subarray(from, to))

// Epicenters from 1990 through 2014, which the first study never read.
const past = new Float64Array(cells.length)
for (const line of read('data/history.csv').trim().split('\n').slice(1)) {
  const [, , lat, lon] = line.split(',')
  past[layout.index(Number(lat), Number(lon))]++
}
const around = new Float64Array(cells.length)
const near = Math.cos(200 / R)
const occupiedPast = cells.flatMap((c, i) => (past[i] ? [[c, i]] : []))
for (const [i, c] of cells.entries())
  for (const [s, j] of occupiedPast)
    if (Math.abs(c.lat - s.lat) < 1.9 && i !== j && dot(c.point, s.point) >= near) around[i] += past[j]

const test = events.filter((e) => e.month >= holdout)
const main = test.reduce((a, b) => (b.mag > a.mag ? b : a))
const driver = route(main.point, nodes)[2].id
const inSequence = (e) =>
  Date.parse(e.time) >= Date.parse(main.time) - 10 * 86400e3 && dot(e.point, main.point) > Math.cos(600 / R)

function compare({ keep = () => true, extra = () => [], tests = test, cap = Infinity } = {}) {
  const used = cells.flatMap((_, i) => (keep(i) ? [i] : []))
  const n = new Float64Array(cells.length)
  for (const e of tests) n[layout.index(e.lat, e.lon)]++
  const logs = {}
  for (const variant of ['baseline', 'both']) {
    const rows = used.map((i) => ({
      x: [...spatialTerms(cells[i], variant), ...extra(i)],
      n: count(cells[i], calibration, holdout),
      offset: 0,
    }))
    const beta = fit([rows])
    const logits = rows.map((r) => sum(r.x.map((v, j) => v * beta[j])))
    const top = logits.reduce((a, b) => Math.max(a, b))
    const norm = top + Math.log(sum(logits.map((v) => Math.exp(v - top))))
    logs[variant] = logits.map((v) => v - norm)
  }
  const rows = used.map((i, k) => ({ i, n: Math.min(cap, n[i]), d: logs.both[k] - logs.baseline[k] }))
  const total = sum(rows.map((r) => r.n))
  return { events: total, gain: round(sum(rows.map((r) => r.n * r.d)) / total), rows }
}

const all = compare()
const lift = new Map(all.rows.map((r) => [r.i, r.d]))
const ranked = all.rows.map((r) => ({ ...r, nats: r.n * r.d })).sort((a, b) => b.nats - a.nats)
const share = (k) => round(sum(ranked.slice(0, k).map((r) => r.nats)) / sum(ranked.map((r) => r.nats)))

// If a sequence of the same size had struck another group, spread over its
// cells as its earlier earthquakes were, what would the same model have scored?
const size = test.filter(inSequence).length
const groups = [...new Set(groupOf)].map((group) => {
  const own = cells.flatMap((c, i) => (groupOf[i] === group ? [[count(c, 0, calibration), lift.get(i)]] : []))
  const n = sum(own.map((r) => r[0]))
  return { group, n, mean: n ? sum(own.map(([k, d]) => k * d)) / n : 0 }
})
const eligible = groups.filter((g) => g.n >= 20)
const elsewhere = eligible.map((g) => ({
  group: g.group,
  gain: round((all.gain * all.events - sum(test.filter(inSequence).map((e) => lift.get(layout.index(e.lat, e.lon)))) + size * g.mean) / all.events),
}))
const positive = elsewhere.filter((g) => g.gain > 0).length

// The published depth fit, which kept every exact 10 km depth.
const fitted = prepare(JSON.parse(read('public/data/model.json')).nodes)[2].map((f) => {
  const depths = crossings(f).flat().map((p) => p[2])
  return { group: f.id, train: f.train, at_ten: f.at_ten, points: depths.length, near_ten: depths.filter((z) => Math.abs(z - 10) < 8).length }
})
const crossed = fitted.filter((f) => f.points)

const pick = ({ events, gain }) => ({ events, gain })
const history = (i) => [Math.log1p(past[i]), Math.log1p(around[i])]
const kamchatka = {
  status: 'explanation of an inspected result',
  mainshock: { id: main.id, time: main.time, lat: main.lat, lon: main.lon, mag: main.mag, group: driver },
  sequence_events: size,
  published: pick(all),
  top_cell_share: { 1: share(1), 5: share(5), 20: share(20) },
  top_cells: ranked.slice(0, 5).map((r) => ({ lat: round(cells[r.i].lat), lon: round(Math.atan2(cells[r.i].point[1], cells[r.i].point[0]) / (Math.PI / 180)), events: r.n, nats: round(r.nats), before: count(cells[r.i], 0, calibration), since_1990: past[r.i] })),
  without_sequence: pick(compare({ tests: test.filter((e) => !inSequence(e)) })),
  without_group: pick(compare({ keep: (i) => groupOf[i] !== driver, tests: test.filter((e) => groupOf[layout.index(e.lat, e.lon)] !== driver) })),
  one_event_per_cell: pick(compare({ cap: 1 })),
  with_history: pick(compare({ extra: history })),
  with_history_without_sequence: pick(compare({ extra: history, tests: test.filter((e) => !inSequence(e)) })),
  same_sequence_elsewhere: { groups: elsewhere.length, positive, gains: elsewhere.sort((a, b) => b.gain - a.gain) },
}
assert(size > 100 && size < test.length)
const out = {
  kamchatka,
  crossings: {
    groups: fitted.length,
    with_crossing: crossed.length,
    mostly_within_8_km_of_10_km: crossed.filter((f) => f.near_ten > f.points / 2).length,
    detail: crossed.map(({ points, near_ten, ...f }) => ({ ...f, share_near_ten: round(near_ten / points) })),
  },
}
assert.equal(kamchatka.published.gain, round(JSON.parse(read('public/data/occurrence.json')).spatial.both.gain))
writeFileSync(path('public/data/diagnosis.json'), JSON.stringify(out, null, 2) + '\n')
const { same_sequence_elsewhere: s, ...brief } = kamchatka
console.log(JSON.stringify(brief, null, 1), s.groups, s.positive)
console.log({ ...out.crossings, detail: undefined })
