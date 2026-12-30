import './css.mjs'
import assert from 'node:assert/strict'
import test from 'node:test'
const { ago, arrivals, minute, recent, watch } = await import('../src/realtime.ts')
const { across, drum, stamp, tall, week } = await import('../src/now.ts')
const { overhead, sunlight } = await import('../src/sun.ts')
const { beam, Pulses } = await import('../src/pulses.ts')
const { around, covered, crossing, free, hand, inZone, Sparks, travelling, zoneRadius } = await import('../src/signals.ts')
const { Cells } = await import('../src/outlook.ts')
const { screen } = await import('../src/ellipsoid.ts')

const near = (a, b, e) => assert(Math.abs(a - b) < e, `${a} is not within ${e} of ${b}`)
// The summary feed has more columns than the catalog, in another order.
const head = 'time,latitude,longitude,depth,mag,magType,nst,gap,dmin,rms,net,id,updated,place,type'
const row = (id, time, mag, type = 'earthquake') => `${time},-20.5,-178.25,612.3,${mag},mww,,,,,us,${id},${time},"12 km E of Somewhere, Tonga",${type}`
const feed = (...rows) => [head, ...rows].join('\n')
const older = row('a', '2026-12-23T01:00:00.000Z', 4.6),
  newer = row('b', '2026-12-23T02:00:00.000Z', 5.1)

test('live earthquakes never carry a depth', () => {
  const list = recent(feed(older, newer))
  assert.deepEqual(Object.keys(list[0]).sort(), ['id', 'mag', 'place', 'point', 'time'])
  assert(!JSON.stringify(list).includes('612'))
})

test('the feed lists earthquakes newest first and skips blasts', () => {
  const list = recent(feed(older, newer, row('c', '2026-12-23T03:00:00.000Z', 2.6, 'quarry blast')))
  assert.deepEqual(list.map((e) => e.id), ['b', 'a'])
  assert.equal(list[0].time, Date.parse('2026-12-23T02:00:00.000Z'))
  assert.equal(list[0].place, '12 km E of Somewhere, Tonga')
})

test('only later answers bring news, and corrections do not', () => {
  const first = recent(feed(older)),
    second = recent(feed(row('a', '2026-12-23T01:00:00.000Z', 4.8), newer))
  assert.deepEqual(arrivals(undefined, first), [])
  assert.deepEqual(arrivals(first, second).map((e) => e.id), ['b'])
})

test('ages stay short', () => {
  assert.deepEqual([-5, 59_999, minute, 59 * minute, 60 * minute, 47 * 60 * minute, 72 * 60 * minute].map(ago), ['just now', 'just now', '1 min ago', '59 min ago', '1 h ago', '47 h ago', '3 days ago'])
})

test('a silent USGS keeps the last list and says so', async (t) => {
  const { fetch } = globalThis
  t.mock.method(console, 'warn', () => {})
  globalThis.document = { hidden: true, addEventListener() {} }
  t.after(() => {
    globalThis.fetch = fetch
    delete globalThis.document
  })
  const answers = [() => new Response(feed(older)), () => new Response('', { status: 503 }), () => new Response(feed(older, newer))]
  globalThis.fetch = async () => answers.shift()()
  const heard = []
  let tell
  const next = () => new Promise((done) => (tell = done))
  let wait = next()
  const ask = watch((news) => (heard.push(news), tell()))
  for (let i = 0; i < 2; i++) {
    await wait
    wait = next()
    ask()
  }
  await wait
  assert.deepEqual(heard.map((n) => [n.online, n.list.length, n.added.length]), [[true, 1, 0], [false, 1, 0], [true, 2, 1]])
  assert.equal(heard[1].at, heard[0].at, 'a failure does not refresh the time')
})

test('the week strip keeps marks inside and leaves feed text out of its markup', () => {
  assert(across(0) > across(week) && across(week) >= 0 && across(0) <= 254)
  assert(tall(2.5) >= 3 && tall(5) > tall(4) && tall(9.5) <= 54)
  const now = Date.parse('2026-12-23T03:00:00.000Z')
  const svg = drum([{ ...recent(feed(older))[0], place: '<img>', mag: 5.8 }], now)
  assert(!svg.includes('<img>') && !/NaN|undefined/.test(svg))
  assert.equal(svg.match(/<circle/g).length, 1)
})

test('the Sun is overhead where almanacs put it', () => {
  // The 2026 solstices and March equinox.
  near(overhead(Date.UTC(2026, 5, 21, 8, 24)).lat, 23.44, 0.02)
  near(overhead(Date.UTC(2026, 11, 21, 20, 50)).lat, -23.44, 0.02)
  near(overhead(Date.UTC(2026, 2, 20, 14, 46)).lat, 0, 0.02)
  // The equation of time is +16.4 minutes in early November and -14.2 in mid February.
  near(overhead(Date.UTC(2026, 10, 3, 12)).lon, -16.4 / 4, 0.1)
  near(overhead(Date.UTC(2026, 1, 11, 12)).lon, 14.2 / 4, 0.1)
  near(Math.hypot(...sunlight(Date.UTC(2027, 0, 1))), 1, 1e-12)
})

test('pulses rest when nothing is recent or motion is unwelcome', () => {
  const pulses = new Pulses(),
    now = Date.parse('2026-12-23T03:00:00.000Z')
  pulses.live = recent(feed(older))
  assert(pulses.active(0, now, false))
  assert(!pulses.active(0, now, true))
  assert(!pulses.active(0, now + 24 * 60 * minute, false))
})

test('surface waves reach the far side in about an hour and a half, then stop', () => {
  near(crossing / minute, 88, 1)
  near(covered(crossing / 2), Math.PI / 2, 1e-9)
  assert.equal(covered(0), undefined)
  assert.equal(covered(crossing + 1), undefined)
  const now = Date.parse('2026-12-23T02:40:00.000Z')
  const list = recent(feed(older, newer, row('d', '2026-12-23T02:30:00.000Z', 3.1)))
  assert.deepEqual(travelling(list, now).map((e) => e.id), ['b'], 'small and old ones send none')
})

test('a wave front stays at one distance, also around a pole', () => {
  for (const p of [[0, 0, 1], [1, 0, 0], [0.6, 0, -0.8]])
    for (const q of around(p, 1.1, 20)) {
      near(Math.hypot(...q), 1, 1e-12)
      near(p[0] * q[0] + p[1] * q[1] + p[2] * q[2], Math.cos(1.1), 1e-12)
    }
})

test('forecast taps follow the tilted ellipse and leave nearby earthquake dots selectable', () => {
  const axes = [[0, 1, 0], [0, 0, 1], [1, 0, 0]]
  const v = { x: 430, y: 1880, r: 2000 }
  const radius = zoneRadius(v.r)
  // Rotate the ellipse away from both screen axes. The screen y axis points down.
  function tap(z, radial = 0, tangent = 0) {
    const d = Math.sqrt(1 - z * z)
    const point = [z, 0.6 * d, 0.8 * d]
    const at = screen(v, axes, point)
    return inZone(v, axes, point, at.x + 0.6 * radial + 0.8 * tangent, at.y - 0.8 * radial + 0.6 * tangent)
  }
  assert(tap(0.5, radius / 2 + 3))
  assert(!tap(0.5, radius / 2 + 5))
  assert(tap(0.5, 0, -radius - 3))
  assert(!tap(0.5, 0, -radius - 5))
  assert(!tap(0.5, radius * 0.45, radius * 0.7), 'outside the ellipse but inside its bounding box')
  assert(tap(0.1, radius / 4 + 3), 'minimum drawn width near the limb')
  assert(!tap(0.1, radius / 4 + 5))
  assert(!tap(0.05), 'below the visibility threshold')
  assert(!tap(-0.5), 'far side')
})

test('labels never cover each other, and cover marks only when they must', () => {
  const right = [100, 0, 50, 20],
    left = [20, 0, 50, 20],
    mark = [110, 5, 10, 10]
  assert.equal(free([right, left], [], []), right)
  assert.equal(free([right, left], [[140, 10, 50, 20]], []), left)
  assert.equal(free([right, left], [], [mark]), left)
  assert.equal(free([right, left], [left], [mark]), right, 'a mark gives way before a label')
  assert.equal(free([right, left], [right, left], []), undefined)
  assert.equal(free([right], [[150, 0, 50, 20]], []), right, 'touching is not covering')
})

test('the dial has midnight at the top and noon at the bottom', () => {
  near(hand(Date.UTC(2026, 11, 24)), -Math.PI / 2, 1e-12)
  near(hand(Date.UTC(2026, 11, 24, 6)), 0, 1e-12)
  near(hand(Date.UTC(2026, 11, 24, 12)), Math.PI / 2, 1e-12)
  assert.equal(stamp(Date.UTC(2026, 11, 24, 12)), 'Thu 24 Dec, 12:00 UTC')
})

test('flickers fall where the forecast expects events, and nowhere else', () => {
  const cells = new Cells(20)
  const rate = new Float64Array(cells.n)
  rate[7] = 3
  rate[90] = 1
  const sparks = new Sparks(rate, cells)
  const n = new Map()
  for (let i = 0; i < 1000; i++) n.set(sparks.draw(i / 1000), (n.get(sparks.draw(i / 1000)) ?? 0) + 1)
  assert.deepEqual([...n], [[7, 750], [90, 250]])
})

test('only sizes that are recorded worldwide stand up from the globe', () => {
  assert.equal(beam(4.4), 0)
  assert(beam(4.5) > 0 && beam(7) > beam(6))
})
