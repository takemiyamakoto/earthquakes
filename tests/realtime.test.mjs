import './css.mjs'
import assert from 'node:assert/strict'
import test from 'node:test'
const { ago, arrivals, minute, recent, watch } = await import('../src/realtime.ts')
const { across, drum, tall } = await import('../src/now.ts')
const { overhead, sunlight } = await import('../src/sun.ts')
const { Pulses } = await import('../src/pulses.ts')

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

test('the 24-hour strip keeps marks inside and leaves feed text out of its markup', () => {
  assert(across(0) > across(24 * 60 * minute) && across(24 * 60 * minute) >= 0 && across(0) <= 254)
  assert(tall(2.5) >= 3 && tall(5) > tall(4) && tall(9.5) <= 54)
  const now = Date.parse('2026-12-23T03:00:00.000Z')
  const svg = drum([{ ...recent(feed(older))[0], place: '<img>' }], now)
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
