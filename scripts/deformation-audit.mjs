// Why did enabling the frozen response model's shape step leave all hits
// unchanged? Descriptive only. Use the same coefficients for both maps.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { reports, day } from '../src/feed.ts'
import { firstIssue, mask } from '../src/learning.ts'
import { Cells } from '../src/outlook.ts'
import { prepare, forecast, predict, quiet } from '../src/response.ts'
import { checkResponse } from './response-lock.mjs'

const url = (f) => new URL('../' + f, import.meta.url)
const read = (f) => readFileSync(url(f))
const json = (f) => JSON.parse(read(f))
const sha = (f) => createHash('sha256').update(read(f)).digest('hex')
const file = 'public/data/deformation-audit.json'
const scores = 'public/data/response-score.json'
const script = 'scripts/deformation-audit.mjs'
const width = 100
const iso = (time) => new Date(time).toISOString().slice(0, 10)
const ratio = (p, q) => 100 * (p / q - 1)
const sum = (a, key) => a.reduce((s, x) => s + x[key], 0)

// Count both sides of a swap once, even when several epicenters coincide.
// Match the site's exact rank convention, including equal probabilities.
function rank(p, cell) {
  let n = 1
  for (let j = 0; j < p.length; j++)
    if (p[j] > p[cell] || (p[j] === p[cell] && j < cell)) n++
  return n
}

function summary() {
  return {
    count: 0, reached: 0, direct: 0, changed: 0,
    absPct: 0, atLeastTenthPct: 0, atLeastOnePct: 0, recentShare: 0,
  }
}
function add(row, reached, direct, pct, recentShare) {
  row.count++
  row.reached += reached
  row.direct += direct
  row.changed += Number(Math.abs(pct) > 1e-9)
  row.absPct += Math.abs(pct)
  row.atLeastTenthPct += Number(Math.abs(pct) >= 0.1)
  row.atLeastOnePct += Number(Math.abs(pct) >= 1)
  row.recentShare += recentShare
}
function describe({ absPct, recentShare, ...row }) {
  return { ...row, meanAbsPct: absPct / row.count, meanRecentShare: recentShare / row.count }
}

function audit() {
  checkResponse()
  const old = json(scores)
  for (const [f, d] of Object.entries({ ...old.inputsSha256, ...old.codeSha256 }))
    assert.equal(sha(f), d, f)
  const cells = new Cells(240)
  const k = old.selected
  assert.equal(k, Math.ceil(0.05 * cells.n))
  const start = firstIssue
  const end = Date.UTC(2026, 0)
  assert.equal(iso(start), old.firstIssue)
  assert.equal(iso(end), old.endExclusive)
  const rows = reports(read('data/catalog.csv').toString())
    .map(({ time, id, lat, lon, mag, place }) => ({ time: Math.round(time * day), id, lat, lon, mag, place }))
    .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  const bytes = read('public/data/frontier.bin')
  const base = Float64Array.from({ length: cells.n }, (_, i) => bytes.readFloatLE(4 * (3 * cells.n + i)))
  const prior = rows.filter((e) => e.time < start)
  const events = rows.filter((e) => e.time >= start)
  assert.equal(prior.length, old.history)
  assert.equal(events.length, old.replay.all.events)
  assert(events.every((e) => e.time < end))
  const model = json('public/data/response-model.json').models.response
  const data = prepare(cells, base, json('public/data/discovery-volume.json'), prior, events, start, end)
  const frozen = forecast(data, model, 'frozen')
  const response = forecast(data, model, 'response')
  const steps = data.sources.map((s) => predict(s, model, 'response').strength)
  const selected = summary(), edge = summary(), entered = summary(), exited = summary()
  const byDay = Map.groupBy(events, (e) => Math.floor(e.time / day) * day)
  const seen = new Set(), observations = [], days = []
  const reached = new Uint8Array(cells.n), direct = reached.slice()
  for (let time = start; time < end; time += day) {
    const issue = iso(time)
    const t = (time - start) / day
    const a = frozen.run(time), b = response.run(time)
    assert.equal(a.background, b.background)
    const without = mask(a.p), withStep = mask(b.p)
    const batch = byDay.get(time) ?? []
    reached.fill(0)
    direct.fill(0)
    for (const j of data.days[t].active) {
      const s = data.sources[j]
      for (let l = 0; l < s.ids.length; l++) {
        reached[s.ids[l]] = 1
        if (steps[j] * s.bend[l] !== 0) direct[s.ids[l]] = 1
      }
    }
    let cut = Infinity, moved = Infinity, swaps = 0, removed = 0
    const count = (row, i) => {
      const recent = 1 - (data.background[i] * a.background) / (quiet * a.p[i])
      add(row, reached[i], direct[i], ratio(b.p[i], a.p[i]), reached[i] ? recent : 0)
    }
    for (let i = 0; i < cells.n; i++) {
      if (without[i]) {
        cut = Math.min(cut, a.p[i])
        count(selected, i)
      }
      if (withStep[i]) moved = Math.min(moved, b.p[i])
      if (without[i] === withStep[i]) continue
      if (withStep[i]) {
        swaps++
        count(entered, i)
      } else {
        removed++
        count(exited, i)
      }
    }
    assert.equal(swaps, removed)
    // Sort only the upper tail. Expand it if the band contains a large gap.
    const top = []
    for (let i = 0; i < cells.n; i++) if (a.p[i] >= 0.5 * cut) top.push(i)
    if (top.length < k + width)
      for (let i = 0; i < cells.n; i++) if (a.p[i] < 0.5 * cut) top.push(i)
    top.sort((i, j) => a.p[j] - a.p[i] || i - j)
    assert.equal(a.p[top[k - 1]], cut)
    for (let j = k - width; j < k + width; j++) count(edge, top[j])
    const cutoffPct = ratio(moved, cut)
    days.push({ issue, swaps, cutoffPct })
    for (const { lat, lon, id, mag, place } of batch) {
      const cell = cells.index(lat, lon)
      const monthKey = issue.slice(0, 7) + '/' + cell
      const first = !seen.has(monthKey)
      seen.add(monthKey)
      const i = rank(a.p, cell), j = rank(b.p, cell)
      assert.equal(i <= k, Boolean(without[cell]))
      assert.equal(j <= k, Boolean(withStep[cell]))
      const recent = 1 - (data.background[cell] * a.background) / (quiet * a.p[cell])
      observations.push({
        issue, cell, id, lat, lon, place, mag, first,
        frozenRank: i, rank: j, reached: reached[cell], direct: direct[cell],
        recentShare: reached[cell] ? recent : 0,
        frozenMarginPct: ratio(a.p[cell], cut), marginPct: ratio(b.p[cell], moved),
        localPct: ratio(b.p[cell], a.p[cell]), cutoffPct,
        frozenLog: Math.log(a.p[cell]), log: Math.log(b.p[cell]),
        logGain: Math.log(b.p[cell] / a.p[cell]),
      })
    }
  }
  const near = observations.filter((e) => e.frozenRank > k - width && e.frozenRank <= k + width)
  const summarize = (events) => {
    const effects = summary()
    for (const e of events) add(effects, e.reached, e.direct, e.localPct, e.recentShare)
    return {
      ...describe(effects),
      frozenHits: events.filter((e) => e.frozenRank <= k).length,
      hits: events.filter((e) => e.rank <= k).length,
      gained: events.filter((e) => e.frozenRank > k && e.rank <= k).length,
      lost: events.filter((e) => e.frozenRank <= k && e.rank > k).length,
      movedRanks: events.filter((e) => e.rank !== e.frozenRank).length,
      atCutoff: events.filter((e) => e.marginPct === 0).length,
      frozenAtCutoff: events.filter((e) => e.frozenMarginPct === 0).length,
      totalLogGain: sum(events, 'logGain'),
      meanLogGain: sum(events, 'logGain') / events.length,
      frozenLog: sum(events, 'frozenLog') / events.length,
      log: sum(events, 'log') / events.length,
    }
  }
  const groups = {
    all: summarize(observations),
    first: summarize(observations.filter((e) => e.first)),
    repeats: summarize(observations.filter((e) => !e.first)),
    near: summarize(near),
    nearFirst: summarize(near.filter((e) => e.first)),
    nearHits: summarize(near.filter((e) => e.frozenRank <= k)),
    nearMisses: summarize(near.filter((e) => e.frozenRank > k)),
  }
  for (const key of ['all', 'first']) {
    const ref = old.replay[key], r = groups[key]
    assert.equal(r.count, ref.events)
    assert.equal(r.hits, ref.response.hits)
    assert.equal(r.frozenHits, ref.frozen.hits)
    assert(Math.abs(r.log - ref.response.log) < 1e-10)
    assert(Math.abs(r.frozenLog - ref.frozen.log) < 1e-10)
  }
  for (const key of ['gained', 'lost']) assert.equal(groups.all[key], old.replay.comparisons.frozen[key])
  const gap = (e) => Math.abs(e.rank - k - 0.5)
  const sorted = observations.toSorted((x, y) => gap(x) - gap(y))
  const closest = (hit, changed) => sorted.find((e) =>
    (e.rank <= k) === hit && (!changed || Math.abs(e.localPct) > 1e-9)) ?? null
  const swaps = days.filter((x) => x.swaps)
  assert.equal(selected.count, k * days.length)
  assert.equal(edge.count, 2 * width * days.length)
  assert.equal(entered.count, exited.count)
  return {
    sha256: { [script]: sha(script), [scores]: sha(scores) },
    start: iso(start), endExclusive: iso(end), selected: k, cells: cells.n,
    units: {
      comparison: 'Locked Learned response versus identical weights with the shape step disabled. All differences enable the step.',
      first: 'First M4.8+ event per cell per UTC calendar month. Other reports in those cells that month are repeats.',
      near: 'Ranks ' + (k - width + 1) + ' through ' + (k + width) + ' with the step disabled.',
      reached: 'Cell within at least one active source footprint. Recent share is the fraction of its disabled-step probability from recent sources.',
      direct: 'At least one recent source has a nonzero shape term at this cell before spatial normalization. Normalization can also change other cells in the same footprint.',
      changed: 'Absolute local probability change exceeds 1e-9 percent. Ranks and hits use unrounded probabilities.',
      swaps: 'One swap exchanges one cell for another. Area totals count cell-days. Event totals count every report in each group.',
      margins: 'Margin is the percent above or below that map’s cutoff. Local and cutoff changes are percentages of the disabled-step values. Log gains use natural logs.',
      examples: 'Closest examples use rank with the step enabled. At exactly the cutoff the lower cell index wins. The largest near change uses the disabled-step rank band.',
    },
    area: {
      days: days.length, daysWithSwaps: swaps.length, totalSwaps: sum(days, 'swaps'),
      maxDailySwaps: Math.max(...days.map((x) => x.swaps)),
      daysWithCutoffMovement: days.filter((x) => Math.abs(x.cutoffPct) > 1e-9).length,
      maxAbsCutoffPct: Math.max(...days.map((x) => Math.abs(x.cutoffPct))),
      selected: describe(selected), near: describe(edge), entered: describe(entered), exited: describe(exited),
    },
    groups,
    examples: {
      closestMiss: closest(false, false), closestHit: closest(true, false),
      closestChangedMiss: closest(false, true), closestChangedHit: closest(true, true),
      tiedMiss: near.find((e) => e.rank > k && e.marginPct === 0) ?? null,
      largestNearChange: near.toSorted((x, y) => Math.abs(y.localPct) - Math.abs(x.localPct))[0],
    },
    swaps,
  }
}

// Limit rounding to the exported summaries. Counts and score checks use full precision.
const output = audit()
const body = JSON.stringify(output, (_, v) => typeof v === 'number' ? Number(v.toFixed(10)) : v, 2) + '\n'
if (process.argv[2] === '--check') assert.equal(read(file).toString(), body, 'Archived diagnostic changed')
else writeFileSync(url(file), body)
console.log(output.area)
console.table(output.groups)
