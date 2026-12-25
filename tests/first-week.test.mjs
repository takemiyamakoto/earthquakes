import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { pieces } from '../src/experiment.ts'
import { FirstWeek, Gap, logs, normal } from '../src/first-week.ts'
import { Cells, chance } from '../src/outlook.ts'

const law = { size: 0.5, a: 1.05, b: 1.19, width: 0.35, thin: 2.2, usual: 4.15 }
const x = [-1, 0.8, 1.6, -3, -1.2, 2.8, 0.8, -0.3, 0, 0, 0.2, 0, -40, -40, 0.2, 0.5, 0, 0, -1]
const cut = 20_000,
  base = cut - 3670,
  bands = 40
const cells = new Cells(bands)

/** Numbers of 16 bits between limits, as research/first-week writes them. */
function pack(list) {
  const low = Math.min(...list),
    high = Math.max(low + 1e-9, ...list)
  return { limits: [low, high], bytes: Buffer.from(Uint16Array.from(list, (v) => Math.round(((v - low) / (high - low)) * 65535)).buffer) }
}
const flat = Array(cells.n).fill(Math.log(1 + 1e-3))
const maps = [flat, flat, flat, flat, Array(cells.n).fill(3.7), Array(cells.n).fill(0.2), Array(cells.n).fill(0)]

/** A split on one feature, `low` at or below the cut and `high` above it. */
const split = (column, low, high) => [[1, column, 0], [0, low], [0, high]]
const step = 1e-5
const plant = (trees) =>
  Buffer.concat(
    trees.flat().map((node) => {
      if (node.length === 3) return Buffer.from(node)
      const b = Buffer.alloc(3)
      b.writeInt16LE(Math.round(node[1] / step), 1)
      return b
    }),
  )
/** A forecast of one day in two parts. `trees` are the same in each. */
function build({ before = [], after = [], trees = [split(0, 0, 0)], edges = [[0.5]], level = 1, shown = [], ratios = [], start = cut } = {}) {
  const list = [...before, ...after]
  const packed = maps.map(pack)
  const columns = [
    Buffer.from(Uint32Array.from(list, (e) => Math.round((e.time - base) * 864_000)).buffer),
    Buffer.from(Int32Array.from(list, (e) => Math.round(e.lat * 1e4)).buffer),
    Buffer.from(Int32Array.from(list, (e) => Math.round(e.lon * 1e4)).buffer),
    Buffer.from(Uint16Array.from(list, (e) => Math.round(e.mag * 100)).buffer),
  ]
  const ratio = pack(before.length ? ratios : [0])
  const log = (v) => pack(v.length ? v.map((a) => Math.log(Math.max(1e-4, a))) : [0])
  const state = [pack(before.length ? shown.map((s) => s[0]) : [0]), ...[1, 2].map((k) => log(shown.map((s) => s[k])))]
  const keep = (p) => (before.length ? p.bytes : Buffer.alloc(0))
  const forests = { averaged: 'counts', step, sets: [{ columns: [0], edges, forests: [{ bias: 0, trees: trees.length, nodes: trees.flat().length }] }] }
  const model = {
    bands, base, cut: start, through: cut + 10, fade: 1095, floor: 3.95, law,
    events: [before.length, list.length],
    maps: packed.map((p) => p.limits),
    ratio: ratio.limits,
    horizons: [{ days: 1, x, level, shown: state.map((s) => s.limits), parts: [true, false].map((recent) => ({ recent, pace: [0.3, 0.2, 0.9, -0.1, 0.4, recent ? 0.4 : 0, recent ? 0.8 : 0, recent ? -0.6 : 0], forests })) }],
  }
  const engine = new FirstWeek(model, new Uint8Array(Buffer.concat([...packed.map((p) => p.bytes), ...columns, keep(ratio)])))
  engine.add(1, new Uint8Array(Buffer.concat([...state.map(keep), plant(trees), plant(trees)])))
  return engine
}
const quake = (time, lat, lon, mag) => ({ time, lat, lon, mag })
const total = (v) => v.reduce((a, b) => a + b, 0)
const sequence = [
  quake(cut + 1, 10, 20, 7),
  ...Array.from({ length: 20 }, (_, k) => quake(cut + 1.05 + 0.1 * k, 10.1, 20.3, 4.2)),
  ...Array.from({ length: 10 }, (_, k) => quake(cut + 1.1 + 0.2 * k, 10.2, 20.1, 5.2)),
].sort((a, b) => a.time - b.time)

test('the normal curve and the share of a record that a gap leaves', () => {
  for (const [z, p] of [[0, 0.5], [1.96, 0.9750021], [-1, 0.1586553]]) assert.ok(Math.abs(normal(z) - p) < 2e-7)
  const gap = new Gap(law, 3.95)
  assert.equal(gap.recorded(-Infinity), 1)
  const after = [1e-3, 1e-2, 0.03, 0.1].map((s) => gap.recorded(gap.blind(7.5, s)))
  assert.ok(after.every((v, i) => !i || v > after[i - 1]))
  assert.ok(after[0] < 0.05 && after[3] > 0.99)
  // From M4.75 up less is missing, for a shorter time.
  const above = new Gap(law, 4.75)
  assert.ok(above.recorded(above.blind(7.5, 0.01)) > gap.recorded(gap.blind(7.5, 0.01)))
  assert.ok(above.lasts(7.5) < gap.lasts(7.5))
})

test('trees read bins in the same way as a plain walk', () => {
  let seed = 7
  const random = (n) => (seed = (seed * 48_271) % 2_147_483_647) % n
  // Up to four deep, with leaves at any depth. Children follow their parent.
  const tree = () => {
    const nodes = [null]
    const depth = [0]
    for (let i = 0; i < nodes.length; i++) {
      if (depth[i] === 4 || (i && random(4) === 0)) nodes[i] = [0, random(1000) / 1e4 - 0.05]
      else {
        nodes[i] = [nodes.length, 0, random(5)]
        nodes.push(null, null)
        depth.push(depth[i] + 1, depth[i] + 1)
      }
    }
    return nodes
  }
  const walk = (tree, bin) => {
    let node = tree[0]
    while (node.length === 3) node = tree[node[0] + (bin > node[2] ? 1 : 0)]
    return node[1]
  }
  const trees = Array.from({ length: 40 }, tree)
  const engine = build({ trees, edges: [[1, 2, 3, 4, 5]] })
  const [woods] = engine.windows.get(1).parts[0].sets
  const bins = Uint8Array.from({ length: 700 }, () => random(6))
  const chosen = Uint32Array.from({ length: 619 }, (_, i) => 699 - i)
  const got = logs(woods, bins, chosen)
  got.forEach((v, i) => assert.ok(Math.abs(v - trees.reduce((a, t) => a + walk(t, bins[chosen[i]]), 0)) < 40 * 1e-5))
})

test('nothing after the issue changes a forecast, and what precedes it does', () => {
  const engine = build()
  engine.tell(sequence)
  const issue = cut + 2
  const all = engine.at(issue, 1)
  engine.tell(sequence.filter((e) => e.time < issue))
  assert.deepEqual(engine.at(issue, 1).rate, all.rate)
  for (const gone of [(e) => e.mag < 4.75, (e) => e.mag >= 4.75 && e.mag < 6]) {
    engine.tell(sequence.filter((e) => e.time >= issue || !gone(e)))
    assert.notDeepEqual(engine.at(issue, 1).rate, all.rate)
  }
  // M4.75 to M4.79 are in neither table behind the design, and M3.9 is too small.
  engine.tell([...sequence, quake(cut + 1.5, 10, 20, 4.77), quake(cut + 1.5, 10, 20, 3.9)])
  assert.deepEqual(engine.at(issue, 1).rate, all.rate)
})

test('a forecast starts from the quiet level and rises around a large earthquake', () => {
  const engine = build({ level: 1.1 })
  const mean = 1.1 * Math.exp(-1) * Math.exp(0.4)
  const calm = engine.at(cut + 1, 1)
  assert.ok(Math.abs(total(calm.rate) / mean - 1) < 1e-3)
  assert.ok(calm.rate.every((v, i) => Math.abs(v / calm.usual[i] - 1) < 1e-6))
  engine.tell(sequence)
  const f = engine.at(cut + 2, 1)
  assert.equal(f.issue, cut + 2)
  assert.ok(Math.abs(total(f.usual) / mean - 1) < 1e-3)
  const [here, far] = [cells.index(10, 20), cells.index(-10, -160)]
  assert.ok(f.rate[here] > 100 * f.usual[here])
  assert.ok(Math.abs(f.rate[far] / f.usual[far] - 1) < 1e-6)
  assert.ok(chance(total(f.rate)) < 1)
  assert.ok(total(engine.at(cut + 9, 1).rate) < 0.5 * total(f.rate))
})

test('sequences that produce more than expected are expected to go on', () => {
  const engine = build()
  const alone = [sequence[0]]
  const rich = [...alone, ...Array.from({ length: 60 }, (_, k) => quake(cut + 1.3 + 0.01 * k, 10.1, 20.1, 4.1))]
  const sum = (list) => {
    engine.tell(list)
    return total(engine.at(cut + 2, 1).rate)
  }
  assert.ok(sum(rich) > 1.5 * sum(alone))
})

test('it makes no difference on which side of the cut an earthquake struck', () => {
  const whole = build()
  whole.tell(sequence)
  const f = whole.at(cut + 2.5, 1)
  // What the first engine worked out for itself is what the exporter stores.
  const { fresh } = whole.windows.get(1)
  const { start, of, share } = fresh.traits.links
  const split = cut + 1.7
  const before = sequence.filter((e) => e.time < split)
  const shown = before.map((_, j) => [fresh.traits.known[j], 0, 0])
  before.forEach((e, j) => {
    for (let s = start[j]; s < start[j + 1]; s++) shown[of[s]][e.mag < 4.75 ? 2 : 1] += share[s]
  })
  const cutoff = build({ before, after: sequence.slice(before.length), shown, ratios: [...whole.freshRatio.slice(0, before.length)], start: split })
  assert.equal(cutoff.later.length, sequence.length - before.length)
  const g = cutoff.at(cut + 2.5, 1)
  // Shares above one would make records grow without end along a sequence.
  const { known, links } = cutoff.windows.get(1).old
  known.forEach((v, j) => {
    const sum = links.share.slice(links.start[j], links.start[j + 1]).reduce((a, b) => a + b, 0)
    assert.ok(sum <= v + 1e-6 && v <= 1)
  })
  assert.ok(total(f.rate) > 2 * total(f.usual))
  f.rate.forEach((v, i) => assert.ok(Math.abs(g.rate[i] / v - 1) < 3e-3, `${g.rate[i]} ${v}`))
})

test('an earthquake that no earlier one reaches has no parent', () => {
  for (const apart of [1, 2, 3, 4, 6]) {
    const engine = build({ after: [quake(cut + 1, 10, 20, 4.2), quake(cut + 1.5, 10, 20 + apart, 5)] })
    assert.ok(total(engine.at(cut + 2, 1).rate) > 0, 'a sum of ' + total(engine.at(cut + 2, 1).rate) + ' at ' + apart + ' degrees')
    assert.ok(engine.windows.get(1).fresh.traits.links.share.every(Number.isFinite))
  }
})
test('answers kept from another issue do not leak into the next', () => {
  const trees = [split(0, -0.1, 0.3)]
  const [a, b] = [build({ trees }), build({ trees })]
  a.tell(sequence)
  b.tell(sequence)
  a.at(cut + 1, 1)
  a.at(cut + 9, 1)
  assert.deepEqual(a.at(cut + 2, 1).rate, b.at(cut + 2, 1).rate)
  assert.throws(() => a.at(cut - 1, 1), /starts later/)
  assert.throws(() => a.at(cut + 2, 7), /No first-week forecast/)
})

test('the published files give the counts of the frozen Rust forecast', () => {
  const read = (name) => readFileSync(new URL('../public/data/' + name, import.meta.url))
  const model = JSON.parse(read('first-week.json'))
  const engine = new FirstWeek(model, new Uint8Array(read('first-week.bin')))
  const kept = JSON.parse(readFileSync(new URL('first-week.json', import.meta.url)))
  assert.deepEqual(kept.map((k) => k.days), [1, 7, 30])
  for (const { days, issue, cells: want } of kept) {
    engine.add(days, new Uint8Array(read(`first-week-${days}.bin`)))
    const { level } = model.horizons.find((h) => h.days === days)
    const { rate } = engine.at(issue, days, { only: want.map(([c]) => c) })
    const [a, b] = [total(want.map(([c]) => rate[c] / level)), total(want.map(([, v]) => v))]
    assert.ok(Math.abs(a / b - 1) < 0.01, `${days} days: ${a} for ${b}`)
    for (const [c, v] of want) assert.ok(Math.abs(Math.log(rate[c] / level / v)) < 0.1, `${days} days, cell ${c}: ${rate[c] / level} for ${v}`)
  }
})
test('requests for small earthquakes stay below what USGS returns at once', () => {
  assert.deepEqual(pieces(0, 100), [[0, 100]])
  const list = pieces(20_809, 21_174)
  assert.equal(list.at(-1)[1], 21_174)
  assert.ok(list.every(([a, b], i) => b - a <= 150 && (!i || a === list[i - 1][1])))
})
