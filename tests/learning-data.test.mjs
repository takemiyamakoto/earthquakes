import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { setImmediate } from 'node:timers/promises'
import { day } from '../src/feed.ts'
import { endOfArchive, limit, observeArchive } from '../src/learning-data.ts'

const csv = readFileSync(new URL('../data/confirm-2026.csv', import.meta.url), 'utf8')
const header = 'time,id,latitude,longitude,depth,mag,place,type'
const revised = '2026-12-20T00:32:44.682Z,us7000u7cg,10,180,33,5.1,"Place, Land",earthquake'
const later = '2026-12-22T01:02:03.456Z,z,-90,-180,42,4.8,Place,earthquake'
const tied = later.replace(',z,', ',a,')
const rows = [revised, later, tied]
const table = (list) => [header, ...list].join('\n') + '\n'

// No live requests. Drive the UTC clock, visibility listener and storage separately.
function browser(t) {
  const doc = Object.assign(new EventTarget(), { hidden: false })
  const subscriptions = []
  t.after(() => subscriptions.forEach((s) => s.stop()))
  const calls = []
  const states = []
  const data = {
    now: endOfArchive + 2 * day - 1,
    saved: null,
    csv: table(rows),
    count: rows.length,
    status: 200,
    delay: undefined,
    wait: 0,
    timer: undefined,
    blocked: false,
  }
  function global(key, value) {
    const old = Object.getOwnPropertyDescriptor(globalThis, key)
    Object.defineProperty(globalThis, key, { value, configurable: true })
    t.after(() => {
      if (old) Object.defineProperty(globalThis, key, old)
      else delete globalThis[key]
    })
  }
  global('document', doc)
  global('window', {
    setTimeout: (f, wait) => {
      data.timer = f
      data.wait = wait
      return 0
    },
  })
  global('localStorage', {
    getItem: () => {
      if (data.blocked) throw Error('Blocked')
      return data.saved
    },
    setItem: (_, v) => {
      if (data.blocked) throw Error('Blocked')
      data.saved = v
    },
  })
  t.mock.method(Date, 'now', () => data.now)
  t.mock.method(globalThis, 'fetch', async (path, { signal }) => {
    const url = new URL(path)
    calls.push({ url, signal })
    if (data.delay) await data.delay
    return new Response(url.pathname.endsWith('/count') ? String(data.count) : data.csv, {
      status: data.status,
    })
  })
  const open = () => {
    const subscription = observeArchive(csv, (s) => states.push(s))
    subscriptions.push(subscription)
    return subscription
  }
  function visible(on) {
    doc.hidden = !on
    doc.dispatchEvent(new Event('visibilitychange'))
  }
  return { data, calls, states, open, visible, state: () => states.at(-1) }
}

test('only complete UTC days enter a sorted, depth-free catalog with an authoritative replacement overlap', async (t) => {
  const { data, calls, states, open, state } = browser(t)
  const { retry } = open()
  assert.equal(state().events.length, 3367)
  assert.equal(state().status, 'checking')
  assert.equal(state().checked, 0)
  assert.equal(state().end, endOfArchive)
  await setImmediate()
  const current = state()
  assert.equal(current.status, 'online')
  assert.equal(current.checked, data.now)
  assert.equal(current.end, endOfArchive + day)
  assert.equal(data.wait, 1)
  assert.equal(current.events.length, 3367 - 15 + 3)
  assert.deepEqual(
    current.events.slice(-3).map((e) => e.id),
    ['us7000u7cg', 'a', 'z'],
  )
  assert.equal(current.events.at(-3).mag, 5.1)
  assert.equal(current.events.at(-1).time, Date.parse('2026-12-22T01:02:03.456Z'))
  assert.ok(current.events.every((e) => Object.keys(e).sort().join() === 'id,lat,lon,mag,time'))
  assert.ok(JSON.parse(data.saved).events.length === 3)
  assert.doesNotMatch(data.saved, /depth|place|Place/)
  assert.equal(calls.length, 2)
  for (const { url } of calls) {
    assert.equal(url.origin, 'https://earthquake.usgs.gov')
    assert.equal(url.searchParams.get('starttime'), '2026-12-20T00:00:00.000Z')
    assert.equal(url.searchParams.get('endtime'), '2026-12-22T23:59:59.999Z')
    assert.equal(url.searchParams.get('minmagnitude'), '4.8')
    assert.equal(url.searchParams.get('eventtype'), 'earthquake')
  }
  retry()
  await setImmediate()
  assert.equal(state().events, current.events, 'unchanged checks reuse the same input')
  assert.equal(states[0].events.length, 3367)
  data.now++
  data.csv = table([later.replace(',4.8,', ',5.9,'), revised])
  data.count = 2
  data.timer()
  await setImmediate()
  assert.equal(state().end, endOfArchive + 2 * day)
  assert.equal(state().events.at(-1).mag, 5.9)
  assert.equal(state().events.length, current.events.length - 1)
  assert.equal(current.events.at(-1).mag, 4.8)
})

test('failed, partial, duplicate, malformed and future updates never advance the observed period', async (t) => {
  const { data, state, open } = browser(t)
  const { retry } = open()
  await setImmediate()
  const good = state()
  const saved = data.saved
  data.now += day
  for (const bad of [
    later.replace(',z,', ',a,'),
    later.replace(',z,', ',,'),
    later.replace(',-90,', ',,'),
    later.replace(',-90,', ',-91,'),
    later.replace(',-180,', ',181,'),
    later.replace(',4.8,', ',NaN,'),
    later.replace(',4.8,', ',4.7,'),
    later.replace('earthquake', 'explosion'),
    later.replace('2026-12-22', '2026-12-19'),
    later.replace('2026-12-22', '2026-12-24'),
    later.replace('2026-12-22', '2026-02-31'),
    later.slice(0, -5),
    '',
  ]) {
    data.csv = table([revised, bad, tied])
    retry()
    await setImmediate()
    assert.equal(state().status, 'offline', bad)
    assert.equal(state().events, good.events)
    assert.equal(state().end, good.end)
    assert.equal(state().checked, good.checked)
    assert.equal(data.saved, saved)
  }
  data.csv = table(rows)
  data.count++
  retry()
  await setImmediate()
  assert.equal(state().end, good.end)
  data.status = 503
  retry()
  await setImmediate()
  assert.equal(state().end, good.end)
  data.status = 200
  data.count--
  retry()
  await setImmediate()
  assert.equal(state().end, good.end + day)
})

test('reopen uses the last complete snapshot offline, and refuses broken or future caches', async (t) => {
  const { data, state, open } = browser(t)
  const first = open()
  await setImmediate()
  first.stop()
  const known = state()
  const good = JSON.parse(data.saved)
  data.now += day
  data.status = 500
  const reopened = open()
  assert.deepEqual(state().events, known.events)
  await setImmediate()
  assert.equal(state().status, 'offline')
  assert.equal(state().checked, known.checked)
  reopened.stop()
  for (const saved of [
    '{',
    JSON.stringify({ ...good, count: 99 }),
    JSON.stringify({ ...good, end: limit }),
    JSON.stringify({ ...good, checked: data.now + 1 }),
    JSON.stringify({ ...good, events: [{ ...good.events[0], time: limit }, ...good.events.slice(1)] }),
  ]) {
    data.saved = saved
    const current = open()
    assert.equal(state().end, endOfArchive)
    await setImmediate()
    current.stop()
  }
  data.status = 200
  data.blocked = true
  open()
  await setImmediate()
  assert.equal(state().status, 'online')
  assert.equal(state().end, endOfArchive + 2 * day)
})

test('catch-up stops before 2027 even with a later clock, then stays paused across reloads', async (t) => {
  const { data, calls, state, open, visible } = browser(t)
  data.now = limit + 200 * day
  visible(false)
  const sub = open()
  assert.equal(calls.length, 0)
  visible(true)
  await setImmediate()
  assert.equal(state().status, 'paused')
  assert.equal(state().end, limit)
  assert.deepEqual(
    calls.map(({ url }) => url.searchParams.get('endtime')),
    Array(2).fill('2026-12-31T23:59:59.999Z'),
  )
  visible(false)
  visible(true)
  sub.stop()
  open()
  await setImmediate()
  assert.equal(state().status, 'paused')
  assert.equal(calls.length, 2)
})

test('stop and concurrent refreshes cannot publish or persist a late response', async (t) => {
  const { data, calls, states, open, visible } = browser(t)
  let release
  data.delay = new Promise((resolve) => (release = resolve))
  const sub = open()
  sub.retry()
  visible(true)
  assert.equal(calls.length, 2)
  sub.stop()
  assert(calls.every(({ signal }) => signal.aborted))
  release()
  await setImmediate()
  visible(true)
  assert.equal(calls.length, 2)
  assert.equal(states.length, 1)
  assert.equal(data.saved, null)
})

test('a short bundled catalog is rejected and a clock inside it only permits earlier observations', (t) => {
  const { data, calls, state, open } = browser(t)
  assert.throws(() => observeArchive(csv.slice(0, 300), () => {}))
  data.now = endOfArchive - 1
  open()
  assert.equal(calls.length, 0)
  assert.equal(state().end, endOfArchive - day)
  assert(state().events.every((e) => e.time < state().end))
})
