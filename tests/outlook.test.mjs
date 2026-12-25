import './css.mjs'
import assert from 'node:assert/strict'
import test from 'node:test'
const { arrivals, Cells, chance, cutoff, etas, hotspots, lift, Forecaster } = await import('../src/outlook.ts')
const { address, fields, near: town, reports } = await import('../src/feed.ts')
const { around, busiest, change, distance, join, label, odds, overlap, percent, raised, review, wait } = await import('../src/ahead.ts')
const { xyz } = await import('../src/catalog.ts')
const close = (a, b, e = 1e-6) => assert(Math.abs(a - b) < e, `${a} is not ${b}`)

const arc = (a, b) => 6371 * 2 * Math.asin(Math.min(1, Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]) / 2))
// A small Earth with even background, so every number can be checked by hand.
const parameters = [Math.log(4), 0.2, 1.25, -5, -4, 2.3, 0.95, 0]
const toy = (surface = null) => {
  const model = {
    bands: 60, minimum_magnitude: 5, memory_days: 3650, trained_through: '2026-12-22T00:00:00.000Z',
    features: ['triggered share', 'background', 'past month', 'past year', 'quiet time', 'largest recent', 'reach'],
    fixed: [1], ranges: [[0, 1]], horizons: [{ days: 7, parameters, surface }], sizes: [{ magnitude: 5, share: 1 }, { magnitude: 6, share: 0.1 }],
  }
  return new Forecaster(model, new Uint8Array(new Cells(60).n))
}
const total = (f) => f.rate.reduce((a, b) => a + b, 0)

test('cells tile the sphere and neighbor searches match a full scan', () => {
  const cells = new Cells(60)
  for (let i = 0; i < cells.n; i += 41) assert.equal(cells.index(cells.lat[i], cells.lon[i]), i)
  const centers = Array.from(cells.lat, (lat, i) => xyz(lat, cells.lon[i]))
  for (const [lat, lon, km] of [[0, 180, 700], [89, 10, 900], [-90, 0, 400], [47, -179.9, 350], [-62, 33, 1500]]) {
    const found = []
    cells.near(lat, lon, km, (i, x, y, r) => {
      close(Math.hypot(x, y), r, 1e-6)
      close(arc(xyz(lat, lon), centers[i]), r, 1e-3)
      found.push(i)
    })
    assert.equal(new Set(found).size, found.length, 'no cell twice')
    assert.deepEqual(found.sort((a, b) => a - b), centers.flatMap((p, i) => (arc(xyz(lat, lon), p) <= km ? [i] : [])))
  }
  let east
  cells.near(0, 179.9, 800, (i, x) => cells.lon[i] < 0 && (east = x))
  assert(east > 0, 'east stays east across the dateline')
})

test('an aftershock forecast adds exactly the expected offspring', () => {
  const f = toy(),
    q = etas(parameters, 5)
  const quiet = f.at(100, [], 7)
  close(total(quiet), 4 * 7, 1e-6)
  const e = { time: 99, lat: 10, lon: 179.9, mag: 7 }
  const born = q.own(7) * (q.omori(8) - q.omori(1)) * q.inside(7, q.size(7))
  close(total(f.at(100, [e], 7)) - 28, born, 1e-6)
  assert.equal(cutoff(7) > 200, true)
  // The largest increase sits on the epicenter.
  const busy = f.at(100, [e], 7)
  assert.equal(busy.rate.indexOf(Math.max(...busy.rate)), f.cells.index(10, 179.9))
})

test('nothing after the issue time, and nothing small or old, changes a forecast', () => {
  const f = toy({ columns: [0, 2, 3, 4, 5, 6], mean: [0, 0, 0, 5, 0, 0], deviation: [1, 1, 1, 1, 1, 1], bias: 0, tilt: [0.1, 0.1, 0.1, 0.1, 0.1, 0.1], creases: [] })
  const e = { time: 90, lat: -20, lon: -175, mag: 6 }
  const base = f.at(100, [e], 7).rate
  const more = [e, { ...e, time: 100 }, { ...e, time: 104, mag: 9 }, { ...e, mag: 4.9 }, { ...e, time: 100 - 3651, mag: 9 }]
  assert.deepEqual(f.at(100, more, 7).rate, base)
  assert.notDeepEqual(f.at(100, [e, { ...e, time: 99 }], 7).rate, base)
})

test('surfaces bend only past their creases and stay bounded', () => {
  const s = { columns: [1, 0], mean: [2, 0], deviation: [2, 1], bias: 0.1, tilt: [0.5, 0], creases: [{ axes: [[0, 1], [1, -1]], bias: -1, weight: 2 }] }
  close(lift(s, [0, 4]), 0.1 + 0.5 * 1)
  close(lift(s, [-1, 4]), 0.1 + 0.5 + 2 * 1)
  assert.equal(lift(s, [-1e9, 1e9]), 3)
})

test('hotspots never count a cell twice and rank by expected events', () => {
  const f = toy()
  const out = f.at(100, [{ time: 99.9, lat: 38, lon: 142, mag: 8 }, { time: 95, lat: -20, lon: -175, mag: 7 }], 7)
  const spots = hotspots(f.cells, out, 600, 6)
  assert.equal(spots.length, 6)
  close(spots[0].lat, 38, 5)
  close(spots[1].lon, -175, 6)
  assert(spots.every((s, i) => !i || s.expected <= spots[i - 1].expected + 1e-12))
  assert(spots.reduce((a, s) => a + s.expected, 0) < total(out))
  const shaded = busiest(out, 0.5)
  assert(shaded.reduce((a, i) => a + out.rate[i], 0) >= total(out) / 2)
})

test('bunched aftershocks lower a chance, but never below its quiet level', () => {
  assert.equal(arrivals(2, 0.5), 2)
  close(arrivals(2, 0.5, 1, 3), 0.5 + 1.5 / 3)
  assert.equal(arrivals(0.4, 0.5, 1, 3), 0.4, 'nothing raised, nothing bunched')
  // Few of a bunch are large, so large ones arrive almost one by one.
  close(arrivals(2, 0.5, 0.001, 3) / 0.001, 2, 0.01)
  const f = toy()
  assert(f.largest(5, 2, 3) < f.largest(5, 2, 1))
})

test('the typical largest size follows the listed shares', () => {
  const f = toy()
  // A tenfold drop per unit, so 10^0.9 times ln 2 events top M5.9 half the time.
  close(f.largest(10 ** 0.9 * Math.LN2), 5.9)
  assert.equal(f.largest(100), undefined, 'beyond the listed sizes')
  close(f.largest(Math.sqrt(10) * Math.LN2), 5.5)
  assert.equal(f.largest(0.1), undefined, 'too few to say')
})

test('the review scores a past forecast on what followed it', () => {
  const known = [{ time: 90, lat: 38, lon: 142, mag: 7 }, { time: 95, lat: 38, lon: 142, mag: 5.5 }, { time: 96, lat: 38, lon: 142, mag: 4.9 }]
  const r = review(toy(), known, 100, 7)
  assert.deepEqual([r.recorded, r.inside], [1, 1])
  assert(r.expected > 28 && r.area < 1)
})

test('the feed keeps quoted places, skips blasts and never keeps a depth', () => {
  assert.deepEqual(fields('a,"b, ""c""",'), ['a', 'b, "c"', ''])
  const csv = 'time,latitude,longitude,depth,mag,id,place,type\n2026-12-22T12:00:00.000Z,1,2,600,5.1,x,"70 km W of Town, Land",earthquake\n2026-12-22T01:00:00.000Z,1,2,3,6,y,"Pit",mining explosion\n2026-12-22T00:00:00.000Z,1,-179,3,,z,Nowhere,earthquake\n'
  const rows = reports(csv)
  assert.equal(rows.length, 1)
  assert.equal(rows[0].time % 1, 0.5)
  assert(!('depth' in rows[0]))
  assert.equal(town(rows[0].place), 'Town, Land')
  assert.equal(town('Kermadec Islands region'), 'Kermadec Islands region')
  assert.equal(label({ lat: 1, lon: 2 }, rows), 'Town, Land')
  assert.equal(new URL(address('2026-12-22T00:00:00.000Z', 5)).searchParams.get('minmagnitude'), '5')
  assert.throws(() => reports('<html>\nbusy'))
})

test('fresh reports replace bundled ones without gaps or repeats', () => {
  const [old, held, renamed, today] = [60, 95, 95, 100].map((time, i) => ({ time, lat: 0, lon: i, mag: 5, id: 'e' + time, place: i === 1 ? '' : 'Somewhere' }))
  const since = overlap(98, 100)
  assert.equal(since, 69)
  assert.deepEqual(join([old, held], [renamed, today], since), [old, renamed, today])
  // Long after training, nothing between the two sources goes missing.
  assert.equal(overlap(98, 500), 98)
})

test('chances and waits read plainly', () => {
  close(chance(0.5), 1 - Math.exp(-0.5))
  assert.deepEqual([0.9999, 0.42, 0.0523, 0.0004].map(percent), ['over 99%', '42%', '5.2%', 'under 0.1%'])
  assert.deepEqual([0.01, 1 / 24, 0.5, 9, 100, 4000].map(wait), ['14 minutes', '1 hour', '12 hours', '9 days', '3 months', '11 years'])
  assert.deepEqual([change(0.079, 2.3), change(0.92, 1.1)], ['Up from 7.9% when quiet', 'Near its quiet level of 92%'])
})

test('raised places stand above their quiet level, stay apart and keep listed circles', () => {
  const forecaster = toy()
  const { cells } = forecaster
  const quiet = forecaster.at(100, [], 7)
  assert.deepEqual(raised(cells, quiet, 300, 5), [], 'a quiet Earth has none')
  const shocks = [{ time: 98, lat: 38, lon: 142, mag: 7.5 }, { time: 99, lat: -20, lon: -70, mag: 7 }, { time: 99, lat: 39, lon: 143, mag: 6.5 }]
  const f = forecaster.at(100, shocks, 7)
  const list = raised(cells, f, 300, 5)
  assert(list.length >= 2)
  for (const [i, a] of list.entries()) {
    let sum = 0
    cells.near(a.lat, a.lon, 300, (c) => (sum += f.rate[c]))
    close(a.expected, sum, 1e-9)
    assert(a.expected >= 1.5 * a.usual)
    for (const b of list.slice(0, i)) assert(distance(a, b) >= 600 && b.expected - b.usual >= a.expected - a.usual)
  }
  const known = hotspots(cells, f, 300, 8)
  const shared = raised(cells, f, 300, 5, known)
  assert(shared.some((s) => s.cell === known[0].cell), 'the same place keeps its circle')
})

test('a place is described by what was recorded there, and nothing later', () => {
  const at = (time, mag, lat = 10) => ({ time, mag, lat, lon: 20, id: '', place: '' })
  const spot = { lat: 10, lon: 20 }
  assert.equal(around(spot, [], 100), 'None of M5+ recorded there in a year.')
  assert.equal(around(spot, [at(98, 6.1), at(101, 8), at(99, 4.9), at(99, 7, 20)], 100), 'M6.1 recorded there 2 days ago.')
  assert.equal(around(spot, [at(98, 5.1), at(80, 6)], 100), '2 of M5+ recorded there in 30 days, up to M6.0.')
  assert.equal(around(spot, [at(-20, 6.9)], 100), 'None of M5+ there in 30 days. M6.9 struck 4 months ago.')
})

test('odds count bunches and never fall below the quiet level', () => {
  const p = odds({ expected: 2, usual: 0.5 }, 1, 4)
  close(p.quiet, 1 - Math.exp(-0.5))
  close(p.now, 1 - Math.exp(-0.5 - 1.5 / 4))
})

test('the worker answers exactly as the forecaster does, before and after news', async (t) => {
  const forecaster = toy()
  const { model } = forecaster
  let reply
  globalThis.self = { postMessage: (m) => (reply = m) }
  t.after(() => delete globalThis.self)
  await import('../src/ahead.worker.ts')
  const ask = (data) => (globalThis.self.onmessage({ data: { id: 1, ...data } }), assert.equal(reply.error, undefined), reply.result)
  const old = [{ time: 60, lat: 38, lon: 142, mag: 7 }, { time: 97, lat: 1, lon: 2, mag: 5 }]
  const news = [{ time: 97, lat: 1.5, lon: 2, mag: 5.2 }, { time: 99, lat: -20, lon: -70, mag: 6.6 }]
  ask({ kind: 'start', model, bytes: new Uint8Array(new Cells(60).n), shocks: old })
  assert.deepEqual(ask({ kind: 'at', now: 100, days: 7, bunch: 2 }).outlook, forecaster.at(100, old, 7))
  // Asked twice, because the second time reuses what it knows of each shock.
  for (let i = 0; i < 2; i++) {
    ask({ kind: 'known', fresh: structuredClone(news), since: 90 })
    const { outlook, spots } = ask({ kind: 'at', now: 100, days: 7, bunch: 2 })
    assert.deepEqual(outlook, forecaster.at(100, [old[0], ...news], 7))
    assert.deepEqual(spots, hotspots(forecaster.cells, outlook, 300, 8))
  }
  assert.deepEqual(ask({ kind: 'review', now: 100, days: 7 }), review(forecaster, [old[0], ...news], 100, 7))
  globalThis.self.onmessage({ data: { id: 2, kind: 'at', now: 100, days: 9, bunch: 1 } })
  assert.match(reply.error, /9 days/)
})
