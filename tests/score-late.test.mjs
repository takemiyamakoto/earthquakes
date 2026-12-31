import './css.mjs'
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import test from 'node:test'
const { behind, contrasts, horizon, issued, known, table, tally } = await import('../scripts/score_late.mjs')
const { random } = await import('../scripts/score_outlook.mjs')
const { Cells, Forecaster } = await import('../src/outlook.ts')
const close = (a, b, e = 1e-9) => assert(Math.abs(a - b) < e, `${a} is not ${b}`)
const sum = (v) => v.reduce((a, b) => a + b, 0)
const pair = (c, added, reference) => c.find((v) => v.added === added && v.reference === reference)

// A small Earth with its own live model.
const cells = new Cells(60)
const day0 = Date.parse('2027-01-01') / 864e5
const parameters = [Math.log(4), 0.2, 1.25, -5, -4, 2.3, 0.95, 0]
const surface = { columns: [0, 5], mean: [0, 0], deviation: [1, 1], bias: 0, tilt: [0.1, 0.2], creases: [] }
const model = {
  bands: 60, minimum_magnitude: 5, memory_days: 3650, trained_through: '2026-12-22T00:00:00.000Z',
  features: ['triggered share', 'background', 'past month', 'past year', 'quiet time', 'largest recent', 'reach'],
  fixed: [1], ranges: [[0, 1]], horizons: [{ days: 1, parameters, surface }], sizes: [{ magnitude: 5, share: 1 }, { magnitude: 6, share: 0.1 }],
}
const maps = new Uint8Array(cells.n)
const at = (day) => new Date(day * 864e5).toISOString()
const row = (id, day, lat, lon, mag, wait = 0) => [id, at(day), lat, lon, mag, at(day + wait)].join()
const head = 'id,time,latitude,longitude,mag,listed'
const older = `id,time,latitude,longitude,depth,mag\nold,${at(day0 - 40)},10,20,99,5.5\n`
const fresh = [
  head,
  // Large, just past the line where longitudes turn over, and listed at the very
  // moment of the third issue, so that no issue may read it.
  row('big', day0 - 3, 0.5, -179.5, 7.5, 5),
  row('small', day0 - 1, 0, 0, 4.2, 9),
  // Behind it, on the other side of the line.
  row('near', day0 + 0.5, 0.5, 179, 5, 30),
  row('far', day0 + 1.2, -40, 60, 6.1),
  row('last', day0 + 2.9, -40, 60.2, 5.4, 1),
].join('\n')

/** Write uniform forecasts, `rates` being the counts of a cell a day by arm. */
function world(rates, work, { about = {}, issues = 3, drop = 0 } = {}) {
  const folder = mkdtempSync(join(tmpdir(), 'late-'))
  try {
    writeFileSync(folder + '/outlook-model.json', JSON.stringify(model))
    writeFileSync(folder + '/outlook-maps.bin', maps)
    for (const arm of issued) writeFileSync(`${folder}/${arm}.bin`, new Uint8Array(new Float32Array(issues * cells.n - drop).fill(rates[arm]).buffer))
    const starts = Array.from({ length: issues }, (_, k) => day0 + k)
    writeFileSync(folder + '/about.json', JSON.stringify({ days: 1, cells: cells.n, through: day0 - 10, starts, arms: {}, ...about }))
    return work(folder)
  } finally {
    rmSync(folder, { recursive: true })
  }
}
const rates = { aware: 0.0011, unchanged: 0.0009, large: 0.0007, complete: 0.0012 }
const score = (events = table(fresh, older), more, end = day0 + 3) => world(rates, (folder) => horizon({ forecasts: folder, live: folder, end, events, times: 100 }), more)

test('sums add up to the difference in Poisson log score, also within a mask', () => {
  const next = random(1)
  const all = Object.fromEntries([...issued, 'live'].map((a) => [a, Float64Array.from({ length: 40 }, () => 0.01 + next())]))
  const struck = [3, 3, 17, 39]
  for (const mask of [null, Uint8Array.from({ length: 40 }, (_, i) => +(i < 18))]) {
    const out = contrasts.map(() => new Float64Array(4))
    tally(all, struck, Int32Array.from({ length: 40 }, (_, i) => Math.floor(i / 10)), out, 1, mask)
    const inside = (i) => !mask || mask[i]
    const poisson = (r) => sum(struck.filter(inside).map((i) => Math.log(r[i]))) - sum([...r].filter((_, i) => inside(i)))
    contrasts.forEach(([a, b], k) => close(sum(out[k]), poisson(all[a]) - poisson(all[b])))
  }
})

test('every comparison of the protocol is made, the primary one first', () => {
  assert.deepEqual(contrasts.map((c) => c.join('-')), ['aware-unchanged', 'aware-large', 'aware-live', 'unchanged-complete', 'aware-complete', 'unchanged-large'])
})

test('listing times come from the new table and the rest count as listed when they struck', () => {
  const events = table(fresh, older)
  assert.deepEqual(events.map((e) => [e.id, +(e.listed - e.time).toFixed(6)]), [['old', 0], ['big', 5], ['small', 9], ['near', 30], ['far', 0], ['last', 1]])
  assert.throws(() => table(fresh.replace(/listed/, 'seen')), /listing times/)
  assert.throws(() => table(fresh.replace('mag,listed', 'mag,listed,depth')), /depth/)
  assert.throws(() => table(fresh + '\n' + fresh.split('\n')[1]), /twice/)
  assert.throws(() => table(fresh + '\nx,2027-02-01T00:00:00.000Z,1,2,,2027-02-01T00:00:00.000Z'), /not complete/)
  assert.throws(() => table([head, row('x', day0, 1, 2, 5, -0.1)].join('\n')), /before it struck/)
  assert.throws(() => table(fresh, fresh.replace(',listed', ',x').replaceAll('big', 'other')), /overlap/)
})

test('a forecast may read a report from the moment after it is listed', () => {
  const events = [{ listed: 5 }, { listed: 6 }]
  assert.deepEqual([5, 5.1, 6, 7].map((t) => known(events, t).length), [0, 1, 1, 2])
})

test('cells behind a large earthquake lie within 300 km, across the line where longitudes turn over', () => {
  const rad = Math.PI / 180
  const km = (i, e) => {
    const [a, b] = [cells.lat[i] * rad, e.lat * rad]
    return 6371 * Math.acos(Math.min(1, Math.sin(a) * Math.sin(b) + Math.cos(a) * Math.cos(b) * Math.cos((cells.lon[i] - e.lon) * rad)))
  }
  for (const [lat, lon] of [[0.5, -179.5], [-17, 179.9], [52, 180], [88, 10]]) {
    const e = { lat, lon, mag: 6.5, time: 100, listed: 900 }
    const mask = behind(cells, [e], 101)
    assert.deepEqual([...mask], Array.from(mask, (_, i) => +(km(i, e) <= 300)))
    assert(sum(mask) > 0)
  }
  const sides = behind(cells, [{ lat: 0.5, lon: -179.5, mag: 7, time: 100 }], 101)
  assert(sides.some((v, i) => v && cells.lon[i] > 170) && sides.some((v, i) => v && cells.lon[i] < -170))
  // Of M6.5 as rounded, in the 30 days before the issue.
  const count = (mag, issue) => sum(behind(cells, [{ lat: 0, lon: 0, mag, time: 100 }], issue))
  assert.deepEqual([[6.45, 101], [6.44, 101], [7, 100], [7, 130], [7, 130.1]].map((v) => count(...v) > 0), [true, false, false, true, false])
})

test('the scores of uniform forecasts are those worked out by hand', () => {
  const out = score()
  const n = cells.n
  assert.deepEqual([out.days, out.issues, out.events, out.large.events, out.after_large.events, out.elsewhere.events], [1, 3, 3, 1, 1, 2])
  const masked = sum(behind(cells, table(fresh, older), day0 + 2))
  assert(masked >= 2 && masked < 9)
  // Each earthquake gains the log of the ratio, and each cell and day pays the difference.
  const gain = (a, b, count, area) => Math.log(rates[a] / rates[b]) - ((rates[a] - rates[b]) * area) / count
  for (const [a, b] of contrasts.filter((c) => !c.includes('live'))) {
    close(pair(out.contrasts, a, b).gain, gain(a, b, 3, 3 * n), 1e-5)
    close(pair(out.after_large.contrasts, a, b).gain, gain(a, b, 1, 3 * masked), 1e-5)
    close(pair(out.elsewhere.contrasts, a, b).gain, gain(a, b, 2, 3 * (n - masked)), 1e-5)
    // One of M6 or more, against a tenth of all that is expected.
    close(pair(out.large.contrasts, a, b).gain, gain(a, b, 1, 0.3 * n), 1e-5)
  }
  for (const a of issued) {
    close(out.expected[a], 3 * n * rates[a], 1e-3)
    close(out.after_large.expected[a], 3 * masked * rates[a], 1e-3)
    close(out.after_large.expected[a] + out.elsewhere.expected[a], out.expected[a])
    close(out.large.expected[a], 0.1 * out.expected[a])
  }
  const [won, cost] = [pair(out.contrasts, 'aware', 'unchanged').gain, -pair(out.contrasts, 'unchanged', 'complete').gain]
  close(out.won_back, won / cost)
  out.contrasts.forEach((c) => assert(c.n === 3 && c.interval.length === 2 && c.interval[0] <= c.interval[1]))
})

test('the live forecast sees no report before it is listed', () => {
  const live = new Forecaster(structuredClone(model), maps)
  const events = table(fresh, older).filter((e) => e.mag >= 5)
  const total = (list, day) => sum(live.at(day, list, 1).rate)
  const of = (ids) => events.filter((e) => ids.includes(e.id))
  const fair = total(of(['old']), day0) + total(of(['old']), day0 + 1) + total(of(['old', 'far']), day0 + 2)
  const out = score()
  close(out.expected.live, fair, 1e-9)
  const all = [0, 1, 2].reduce((s, k) => s + total(events, day0 + k), 0)
  assert(all > 1.01 * fair, 'the toy case must be able to show a leak')
  // Taking out what is listed after the last issue changes neither its counts nor its order.
  const deleted = events.map((e) => (e.listed >= day0 + 2 ? { ...e, mag: 9 } : e))
  close(score(deleted).expected.live, fair, 1e-9)
  // Listed at once, the same report does count.
  assert(score(events.map((e) => ({ ...e, listed: e.time }))).expected.live > 1.01 * fair)
})

test('forecasts that do not fit the window stop the scorer', () => {
  const about = (v) => () => score(undefined, { about: v })
  assert.throws(about({ days: 7 }), /does not fit/)
  assert.throws(about({ through: day0 + 1 }), /does not fit/)
  assert.throws(about({ through: undefined }), /does not fit/)
  assert.throws(about({ cells: 5 }), /different cells/)
  assert.throws(about({ starts: [day0, day0 + 2, day0 + 3] }), /follow each other/)
  assert.throws(() => score(undefined, {}, day0 + 4), /fill the window/)
  assert.throws(() => score(undefined, { drop: 1 }), /incomplete/)
})

test('the command writes one horizon that the verdicts can read', () => {
  world(rates, (folder) => {
    writeFileSync(folder + '/events.csv', fresh + '\n')
    writeFileSync(folder + '/older.csv', older)
    const run = (...files) => spawnSync('node', ['scripts/score_late.mjs', folder, folder, '2027-01-04', ...files], { encoding: 'utf8' })
    const done = run(folder + '/events.csv', folder + '/older.csv', folder + '/out.json')
    assert.equal(done.status, 0, done.stderr)
    const { horizons } = JSON.parse(readFileSync(folder + '/out.json', 'utf8'))
    assert.equal(horizons.length, 1)
    assert.equal(pair(horizons[0].contrasts, 'aware', 'unchanged').n, 3)
    assert.notEqual(run(folder + '/events.csv', folder + '/out.json').status, 0)
  })
})
