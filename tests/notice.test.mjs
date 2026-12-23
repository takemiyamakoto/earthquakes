import './css.mjs'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
const { due, outlines, words } = await import('../src/notice.ts')
const { raised } = await import('../src/odds.ts')
const { arrivals, chance } = await import('../src/outlook.ts')
const { summary } = await import('../scripts/notice.mjs')
const { random } = await import('../scripts/score_outlook.mjs')
const { xyz } = await import('../src/catalog.ts')

const past = JSON.parse(readFileSync(new URL('../public/data/notice.json', import.meta.url)))
const minute = 60_000
const place = { name: 'Somewhere, Tonga', lat: -20, lon: 179.5, chance: 0.92, usual: 0.41 }

test('only places at the limit or above are named, highest first', () => {
  const spots = [3, 0.6, 9].map((expected, cell) => ({ cell, lat: cell, lon: 0, expected, usual: 0.5 }))
  const list = raised(spots, 0.7, 2.1, (s) => 'place ' + s.cell)
  assert.deepEqual(list.map((s) => s.name), ['place 2', 'place 0'])
  assert.equal(list[1].chance, chance(arrivals(3, 0.5, 1, 2.1)))
  assert.equal(list[1].usual, chance(0.5))
  assert.deepEqual(raised(spots, 0.999, 2.1, () => ''), [])
})

test('the card always calls them odds and says what it misses', () => {
  const now = 1e12
  const some = words({ list: [place], record: past, at: now, failed: false }, now)
  assert.equal(some.kind, 'some')
  assert.equal(some.short, 'High odds in 1 place')
  assert.match(some.text, /^Odds, not warnings\./)
  assert.match(some.text, /377 of 400 earthquakes of M7\+ struck elsewhere/)
  const none = words({ list: [], record: past, at: now, failed: false }, now)
  assert.equal(none.kind, 'none')
  assert.match(none.text, /no sign of safety/)
  for (const { title, lead, text } of [some, none]) assert.doesNotMatch([title, lead, text].join(' '), /alert|predict|will strike/i)
})

test('old or missing odds are never shown as this week\'s', () => {
  const now = 1e12
  assert.equal(words({ list: [], at: 0, failed: false }, now), undefined, 'nothing before the first answer')
  assert.equal(words({ list: [], at: 0, failed: true }, now).kind, 'failed')
  const held = { list: [place], record: past, at: now - 170 * minute, failed: true }
  assert.equal(words(held, now).kind, 'some', 'a short gap keeps the last answer')
  assert.equal(words(held, now + 20 * minute).kind, 'failed')
})

test('odds are worked out again hourly, after a new M5+ and once USGS is back', () => {
  const news = (online, ...mags) => ({ online, list: mags.map((mag, i) => ({ id: mag + '/' + i, mag })) })
  const last = { at: 1e12, latest: '5.1/1' }
  assert.equal(due({ at: 0 }, false, news(true, 4.6), 1e12), true)
  assert.equal(due({ at: 0 }, false, news(false), 1e12), false)
  assert.equal(due(last, false, news(true, 4.6, 5.1), 1e12 + minute), false)
  assert.equal(due(last, false, news(true, 6.2, 5.1), 1e12 + minute), true)
  assert.equal(due(last, false, news(true, 4.6, 5.1), 1e12 + 60 * minute), true)
  assert.equal(due(last, true, news(true, 6.2, 5.1), 1e12 + minute), false)
  assert.equal(due(last, true, news(true, 4.6, 5.1), 1e12 + 10 * minute), true)
})

test('outlines keep 300 km from the center, across the dateline and at a pole', () => {
  for (const at of [place, { ...place, lat: 90, lon: 0 }, { ...place, lat: 0, lon: -180 }]) {
    const c = xyz(at.lat, at.lon)
    const seen = []
    const pen = { ctx: { save() {}, restore() {}, beginPath() {}, stroke() {}, moveTo: (p) => seen.push(p), lineTo: (p) => seen.push(p) }, X: (p) => p, Y: () => 0, front: () => true }
    outlines([at])(pen)
    assert.equal(seen.length, 49)
    for (const p of seen) assert(Math.abs(6371 * Math.acos(p[0] * c[0] + p[1] * c[1] + p[2] * c[2]) - 300) < 1e-3)
  }
})

test('the quoted record adds up, and supports the words on the card', () => {
  assert.equal(past.days, 7)
  assert.equal(past.reliability.reduce((a, b) => a + b.n, 0), 8 * past.weeks)
  assert(past.came <= past.named && past.weeks_named <= past.named)
  assert(past.followed / past.named > 0.9, 'nearly all were aftershock zones')
  assert(past.came / past.named > past.limit && past.range[0] > past.limit, 'odds this high came true at least that often')
})

test('the record counts places, outcomes and missed earthquakes', () => {
  const circle = (issue, expected, came) => ({ issue, lat: 0, lon: 0, expected, usual: 0.4, came })
  const quake = (time, mag, lat) => ({ time, mag, lat, lon: 0 })
  const r = summary(
    [circle(11000, 9, 5.4), circle(11000, 0.5, 0), circle(11007, 9, 0), circle(11200, 0.5, 6)],
    [quake(10990, 6.1, 1), quake(11002, 7.2, 1), quake(11003, 7.4, 30), quake(11300, 8, 0)],
    2.1,
    random(1),
  )
  assert.deepEqual([r.weeks, r.weeks_named, r.named, r.came, r.followed], [3, 2, 2, 1, 2])
  assert.deepEqual(r.large.find((l) => l.magnitude === 7), { magnitude: 7, recorded: 2, named: 1 })
})
