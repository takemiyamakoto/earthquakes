// Post hoc only. Compare the trained shape with its initial shape at the
// same learned component masses. Run with node scripts/direct-diagnosis.mjs.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { firstYear, parseCatalog } from '../src/catalog.ts'
import { decode } from '../src/footprint.ts'
import { Cells } from '../src/outlook.ts'
import { blockIndex } from './score-footprint.mjs'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const digest = (data) => createHash('sha256').update(data).digest('hex')
const { mapsSha256, againstInitial: score } = JSON.parse(read('public/data/direct-score.json'))
const maps = read('public/data/direct.bin')
const csv = read('data/catalog.csv')
assert.equal(digest(maps), mapsSha256)
assert.equal(digest(csv), score.catalogSha256)
const cells = new Cells(score.bands)
const n = cells.n
assert.equal(maps.length, 12 * n)
assert.equal(score.selected, Math.ceil(score.area * n))
// The middle map is the separate constant-depth control.
const pair = Buffer.concat([maps.subarray(0, 4 * n), maps.subarray(8 * n)])
assert.equal(digest(pair), score.mapSha256)
const bytes = pair.buffer.slice(pair.byteOffset, pair.byteOffset + pair.length)
const events = parseCatalog(csv.toString(), []).filter(
  (e) => e.time >= '2024' && e.time < '2026' && e.mag >= 4.8,
)
const direct = decode(cells, bytes, score.selected, events)
const initial = decode(cells, bytes, score.selected, events, n)
const rows = events.map((event) => {
  const cell = cells.index(event.lat, event.lon)
  const month = event.month - 12 * (2024 - firstYear)
  const block = blockIndex(event.lat, event.lon, month)
  const gain = Math.log(direct.probability[cell] / initial.probability[cell])
  const hit = direct.layer.selected[cell]
  const change = hit - initial.layer.selected[cell]
  return { event, cell, block, month, gain, hit, change }
})

const sum = (list, fn) => list.reduce((s, v) => s + fn(v), 0)
function summary(list) {
  const nats = sum(list, (r) => r.gain)
  return {
    events: list.length,
    hits: sum(list, (r) => r.hit),
    gained: list.filter((r) => r.change === 1).length,
    lost: list.filter((r) => r.change === -1).length,
    nats,
    natsPerEvent: list.length ? nats / list.length : null,
  }
}
const all = summary(rows)
const logScore = (model) => sum(rows, (r) => Math.log(model.probability[r.cell])) / rows.length
const initialLogScore = logScore(initial)
const directLogScore = logScore(direct)
assert.equal(all.events, score.events)
assert.equal(all.hits, score.hits)
assert.equal(all.gained, score.geometryOnly)
assert.equal(all.lost, score.historyOnly)
assert.ok(Math.abs(all.natsPerEvent - score.gain) < 1e-12)
assert.ok(Math.abs(directLogScore - initialLogScore - score.gain) < 1e-12)

// Use the initial ranks for both mass sums, including every empty cell.
// Reselecting the top cells on the direct map would obscure which moved.
function rankBand(first, last) {
  const inside = (i) => first <= initial.rank[i] && initial.rank[i] <= last
  let before = 0,
    after = 0
  for (let i = 0; i < n; i++) {
    if (!inside(i)) continue
    before += initial.probability[i]
    after += direct.probability[i]
  }
  const local = rows.filter((r) => inside(r.cell))
  return {
    first,
    last,
    before,
    after,
    net: after - before,
    observedShare: local.length / rows.length,
    ...summary(local),
  }
}

function example({ event: { id, time, place, mag, lat, lon }, cell }) {
  return { id, time, place, mag, lat, lon, initialRank: initial.rank[cell], trainedRank: direct.rank[cell] }
}
const largest = (a, b) => b.event.mag - a.event.mag || a.event.time.localeCompare(b.event.time)
function examples(change) {
  const sorted = rows.filter((r) => r.change === change).sort(largest)
  const groups = Map.groupBy(sorted, (r) => r.cell)
  return Array.from(groups.values())
    .slice(0, 3)
    .map((g) => ({ ...example(g[0]), eventsInCell: g.length }))
}
// The representative event names a block. It need not be the largest
// individual contributor to that block's paired log score.
const blocks = Array.from(
  Map.groupBy(rows, (r) => r.block),
  ([i, list]) => {
    const q = Math.floor(i / (36 * 72))
    return {
      year: 2024 + Math.floor(q / 4),
      quarter: (q % 4) + 1,
      south: 5 * (Math.floor(i / 72) % 36) - 90,
      west: 5 * (i % 72) - 180,
      ...summary(list),
      largest: example(list.sort(largest)[0]),
    }
  },
).sort((a, b) => a.nats - b.nats)
const losses = blocks.slice(0, 3)
const gains = blocks.slice(-3).reverse()
const lossTotal = sum(losses, (b) => b.nats)

// The atlas pinned-depth rule includes other defaults besides exactly 10 km.
const pinned = (z) => [5, 10, 33, 35].includes(z) || (z >= 100 && z % 50 === 0)
const subset = (fn) => summary(rows.filter(({ event }) => fn(event)))
const firstPerMonth = summary(Array.from(Map.groupBy(rows, (r) => r.month * n + r.cell).values(), (g) => g[0]))
assert.ok(Math.abs(firstPerMonth.natsPerEvent - score.firstPerMonth.gain) < 1e-12)
// Factor each cell probability into its band's mass and its share of that
// mass. This separates the shift across the original cutoff from changes
// within those two fixed sets of cells.
const topFivePercent = rankBand(1, score.selected)
const outside = rankBand(score.selected + 1, n)
const betweenNats = sum([topFivePercent, outside], (b) => b.events * Math.log(b.after / b.before))
console.log(
  JSON.stringify(
    {
      comparison: 'Trained shape minus initial shape with the same learned masses, M4.8+, 2024–25. Post hoc.',
      all: { ...all, initialLogScore, directLogScore, selected: score.selected },
      logInterval: score.bootstrap.interval,
      hitRateInterval: score.bootstrap.hitRateInterval,
      byYear: Object.fromEntries([2024, 2025].map((y) => [y, subset((e) => e.time.startsWith(String(y)))])),
      byDepthKm: {
        measuredUnpinned: subset((e) => !pinned(e.depth)),
        exactlyTen: subset((e) => e.depth === 10),
        otherPinned: subset((e) => e.depth !== 10 && pinned(e.depth)),
        withoutTen: subset((e) => e.depth !== 10),
        zeroThrough70: subset((e) => e.depth <= 70),
        over70: subset((e) => e.depth > 70),
      },
      firstPerMonth,
      byInitialRank: {
        topFivePercent,
        outside,
        betweenNats,
        withinNats: all.nats - betweenNats,
      },
      unchangedHitStatus: summary(rows.filter((r) => !r.change)),
      blocks: {
        degrees: 5,
        months: 3,
        occupied: blocks.length,
        threeLargestLosses: {
          events: sum(losses, (b) => b.events),
          nats: lossTotal,
          shareOfNet: lossTotal / all.nats,
        },
        losses,
        gains,
      },
      largestChangedEventsByCell: { gained: examples(1), lost: examples(-1) },
    },
    null,
    2,
  ),
)
