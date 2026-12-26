// Explain the original footprint-score.json without refitting or re-ranking
// from outcomes. Every sensitivity and example below is retrospective.
//     node scripts/footprint-diagnosis.mjs
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { firstYear, parseCatalog, R, rad, wrap } from '../src/catalog.ts'
import { decode } from '../src/footprint.ts'
import { Cells } from '../src/outlook.ts'
import { blockIndex } from './score-footprint.mjs'

const sum = (list, value) => list.reduce((s, row) => s + value(row), 0)
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex')
const read = (name) => readFileSync(new URL('../' + name, import.meta.url))

/** Great-circle distance to the nearest point of any selected cell. For
 * fixed latitude, the nearest longitude maximizes the dot product. At that
 * longitude check the two latitude limits and the interior maximum. */
export function distanceToMask(cells, mask) {
  const boxes = []
  for (const { start, width } of cells.rings) {
    const s = (2 * start) / cells.n - 1,
      n = (2 * (start + width)) / cells.n - 1
    for (let i = start; i < start + width; i++) {
      if (mask[i])
        boxes.push({
          lon: cells.lon[i],
          half: 180 / width,
          s,
          n,
          south: Math.asin(s),
          north: Math.asin(n),
          cosS: Math.sqrt(1 - s * s),
          cosN: Math.sqrt(1 - n * n),
        })
    }
  }
  if (!boxes.length) throw new Error('Empty forecast area')
  return ({ lat, lon }) => {
    if (mask[cells.index(lat, lon)]) return 0
    const y = Math.sin(lat * rad),
      c = Math.cos(lat * rad)
    let best = -1
    for (const box of boxes) {
      const delta = Math.max(0, Math.abs(wrap(lon - box.lon)) - box.half)
      const x = c * Math.cos(delta * rad)
      best = Math.max(best, x * box.cosS + y * box.s, x * box.cosN + y * box.n)
      const peak = Math.atan2(y, x)
      if (peak > box.south && peak < box.north) best = Math.max(best, Math.sqrt(x * x + y * y))
    }
    return R * Math.acos(Math.min(1, best))
  }
}

function proximity(rows, distance, rank, selected, km) {
  const gaps = rows
    .flatMap(({ events, cell }) =>
      events.map((e) => ({
        km: distance(e),
        ranks: rank[cell] - selected,
      })),
    )
    .sort((a, b) => a.km - b.km)
  const n = gaps.length
  return {
    events: n,
    medianKm: n ? (gaps[Math.floor((n - 1) / 2)].km + gaps[Math.floor(n / 2)].km) / 2 : null,
    within10km: gaps.filter((e) => e.km <= 10).length,
    withinOneCellWidth: gaps.filter((e) => e.km <= km).length,
    within100Ranks: gaps.filter((e) => e.ranks <= 100).length,
  }
}

// Each block uses actual epicenters, not their forecast-cell centers.
// Its paired log gains add even when both models miss every event.
function concentration(events, cellOf, gain) {
  const groups = Map.groupBy(events, (e) => blockIndex(e.lat, e.lon, e.month - (2024 - firstYear) * 12))
  const blocks = Array.from(groups, ([i, list]) => {
    const q = Math.floor(i / (36 * 72))
    return {
      year: 2024 + Math.floor(q / 4),
      quarter: (q % 4) + 1,
      south: 5 * (Math.floor(i / 72) % 36) - 90,
      west: 5 * (i % 72) - 180,
      events: list.length,
      nats: sum(list, (e) => gain(cellOf(e))),
    }
  }).sort((a, b) => b.nats - a.nats)
  const top = blocks.slice(0, 2),
    rest = blocks.slice(2)
  return {
    description:
      'The two largest positive contributions were identified after scoring. Each block covers 5° by 5° for one UTC quarter.',
    occupiedBlocks: blocks.length,
    top,
    bottom: blocks.slice(-2).reverse(),
    remainingEvents: sum(rest, (b) => b.events),
    remainingGain: sum(rest, (b) => b.nats) / sum(rest, (b) => b.events),
  }
}

export function diagnose(scores, bytes, csv) {
  assert.equal(digest(bytes), scores.mapSha256, 'Map and score disagree')
  assert.equal(digest(csv), scores.catalogSha256, 'Catalog and score disagree')
  const cells = new Cells(scores.bands)
  const events = parseCatalog(csv.toString(), []).filter((e) => e.time >= '2024' && e.time < '2026' && e.mag >= 4.8)
  const { selected } = scores
  assert.equal(events.length, scores.events)
  assert.equal(cells.n, scores.cells)
  assert.equal(selected, Math.ceil(scores.area * cells.n))
  const buffer = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.length)
  const g = decode(cells, buffer, selected, events)
  const h = decode(cells, buffer, selected, events, cells.n)
  const cellOf = (e) => cells.index(e.lat, e.lon)
  const gain = (i) => Math.log(g.probability[i] / h.probability[i])
  const group = (i) =>
    g.rank[i] <= selected
      ? h.rank[i] <= selected
        ? 'both'
        : 'geometryOnly'
      : h.rank[i] <= selected
        ? 'historyOnly'
        : 'neither'
  const rows = Array.from(Map.groupBy(events, cellOf), ([cell, list]) => ({
    cell,
    group: group(cell),
    events: list,
    n: list.length,
    months: new Set(list.map((e) => e.month)).size,
    gain: gain(cell),
  }))
  const groups = {}
  for (const name of ['both', 'geometryOnly', 'historyOnly', 'neither']) {
    const members = rows.filter((r) => r.group === name)
    const count = sum(members, (r) => r.n)
    const nats = sum(members, (r) => r.n * r.gain)
    groups[name] = {
      cells: 0,
      occupied: members.length,
      events: count,
      nats,
      contribution: nats / events.length,
      cellMonths: sum(members, (r) => r.months),
      firstPerMonthNats: sum(members, (r) => r.months * r.gain),
      geometryMass: 0,
      historyMass: 0,
    }
  }
  for (let i = 0; i < cells.n; i++) {
    const part = groups[group(i)]
    part.cells++
    part.geometryMass += g.probability[i]
    part.historyMass += h.probability[i]
  }
  assert.equal(groups.geometryOnly.events, scores.geometryOnly)
  assert.equal(groups.historyOnly.events, scores.historyOnly)
  assert.equal(groups.both.events + groups.geometryOnly.events, scores.hits)
  assert.equal(groups.both.events + groups.historyOnly.events, scores.historyHits)
  assert.equal(
    sum(Object.values(groups), (p) => p.cellMonths),
    scores.firstPerMonth.events,
  )
  const nats = sum(Object.values(groups), (p) => p.nats)
  assert.ok(Math.abs(nats / events.length - scores.gain) < 1e-12)
  assert.ok(
    Math.abs(
      sum(Object.values(groups), (p) => p.firstPerMonthNats) / scores.firstPerMonth.events - scores.firstPerMonth.gain,
    ) < 1e-12,
  )

  function compare(limit, cap = Infinity) {
    const weight = (r) => Math.min(cap, r.n)
    const hits = (m) => sum(rows, (r) => (m.rank[r.cell] <= limit ? weight(r) : 0))
    const geometryHits = hits(g),
      historyHits = hits(h)
    return { geometryHits, historyHits, difference: geometryHits - historyHits }
  }
  const caps = [1, 2, 5, 10, 20].map((cap) => {
    const count = sum(rows, (r) => Math.min(cap, r.n))
    return {
      cap,
      events: count,
      ...compare(selected, cap),
      gain: sum(rows, (r) => Math.min(cap, r.n) * r.gain) / count,
    }
  })
  const areas = Array.from({ length: 10 }, (_, i) => {
    const area = (i + 1) / 100,
      count = Math.ceil(area * cells.n)
    return { area, selected: count, ...compare(count) }
  })

  function misses(model, changed) {
    const subset = rows.filter((r) => r.group === changed)
    const distance = distanceToMask(cells, model.layer.selected)
    const stats = (list) => proximity(list, distance, model.rank, selected, cells.km)
    return {
      all: stats(subset.concat(rows.filter((r) => r.group === 'neither'))),
      caughtByOther: stats(subset),
    }
  }
  function examples(name) {
    return rows
      .filter((r) => r.group === name)
      .sort((a, b) => b.n - a.n || a.cell - b.cell)
      .slice(0, 3)
      .map(({ cell, events: list, months, n, gain }) => {
        const { id, time, mag, lat, lon, place } = list.reduce((a, b) => (b.mag > a.mag ? b : a))
        return {
          cell,
          center: [cells.lat[cell], cells.lon[cell]],
          geometryRank: g.rank[cell],
          historyRank: h.rank[cell],
          events: n,
          occupiedMonths: months,
          nats: n * gain,
          first: list[0].time,
          last: list.at(-1).time,
          largest: { id, time, mag, lat, lon, place },
        }
      })
  }
  return {
    about:
      'Descriptive checks of the original fixed 2024–25 M4.8+ maps. Examples, caps and alternate areas were selected after scoring. The primary area remains 5%.',
    catalogSha256: scores.catalogSha256,
    mapSha256: scores.mapSha256,
    events: events.length,
    area: scores.area,
    selected,
    cells: cells.n,
    nats,
    gain: scores.gain,
    interval: scores.bootstrap.interval,
    units:
      'Nats sum log(geometry probability / history probability). Gain is the mean per counted event. Each group contribution divides its nats by all events.',
    sensitivity:
      'Area comparisons use every event. Caps limit each forecast cell across the entire two years at the original area. Differences count geometry hits minus history hits.',
    groups,
    areas,
    caps,
    proximity: {
      description:
        'Distances run from missed epicenters to the nearest point of the area selected by the model that missed them. Rank gaps use that same model’s cutoff.',
      cellWidthKm: cells.km,
      geometryMisses: misses(g, 'historyOnly'),
      historyMisses: misses(h, 'geometryOnly'),
    },
    concentration: concentration(events, cellOf, gain),
    mostEventsInChangedCells: { geometryOnly: examples('geometryOnly'), historyOnly: examples('historyOnly') },
  }
}

export function originalDiagnosis() {
  return diagnose(
    JSON.parse(read('public/data/footprint-score.json')),
    read('public/data/footprint.bin'),
    read('data/catalog.csv'),
  )
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const out = new URL('../public/data/footprint-diagnosis.json', import.meta.url)
  writeFileSync(out, JSON.stringify(originalDiagnosis(), null, 2) + '\n')
}
