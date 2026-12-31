// Check that the Explorer's Live card stays readable at every screen size.
//
//   npm run build && npm run check:card
//   node scripts/check-live-card.mjs [site folder] [folder for screenshots] [visits, as a pattern]
//
// It serves the built site under /earthquakes/ and opens it in Chrome, which
// CHROME can name. USGS is never asked: the earthquakes below are made up and
// the clock is fixed, so every run sees the same places. They carry no depth,
// because the site must not need one.
import { spawn } from 'node:child_process'
import { existsSync } from 'node:fs'
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { createServer } from 'node:http'
import { availableParallelism, tmpdir } from 'node:os'
import { extname, join, normalize } from 'node:path'

const [site = 'dist', shots, only = ''] = process.argv.slice(2)
const clock = Date.parse('2026-12-30T12:00:00Z')
const [minute, hour] = [60_000, 3_600_000]
/** Width and height, by how the device is held. The last two in `sideways` are
 * what is left of a phone's screen below the bars of its browser. */
const sideways = [[667, 375], [844, 390], [568, 320], [740, 360], [932, 430], [667, 331], [844, 340]]
const upright = [[390, 844], [375, 667], [320, 568], [430, 932], [768, 1024], [320, 480], [320, 541]]
const wide = [[1440, 900], [1280, 720], [1024, 768], [1024, 600], [900, 560], [1920, 1080], [1280, 500], [1280, 600], [1280, 651], [844, 651], [1024, 711]]
const sizes = [...sideways, ...upright, ...wide]
const sleep = (ms) => new Promise((done) => setTimeout(done, ms))

// Place, latitude, longitude, hours before the clock and magnitude.
const lone = [
  ['88 km ESE of Petropavlovsk-Kamchatsky, Russia', 52.6, 159.9, 20, 6.4],
  ['South Sandwich Islands region', -56.2, -27.1, 9, 6.3],
  ['41 km W of Port-Vila, Vanuatu', -17.8, 167.9, 5, 6.2],
  ['63 km SW of Puerto Madero, Mexico', 14.3, -92.9, 14, 6.3],
  ['112 km NNE of Tobelo, Indonesia', 2.6, 128.4, 3, 6.1],
]
// Many aftershocks lift the odds for the week high enough for the notice.
const busy = [0, 1, 2].flatMap((k) =>
  Array.from({ length: 24 }, (_, i) => [lone[k][0], lone[k][1] + 0.05 * (i % 7), lone[k][2] + 0.04 * (i % 5), 1 + 1.7 * i, i === 23 ? 7.6 : 5 + 0.1 * (i % 6)]),
)
const feeds = { quiet: lone, busy: [...busy, ...lone] }
const csv = (rows, now) =>
  ['time,latitude,longitude,mag,id,place,type', ...rows.map(([place, lat, lon, ago, mag], i) => `${new Date(now - ago * hour).toISOString()},${lat},${lon},${mag},made-up-${i},"${place}",earthquake`)].join('\n')

const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.svg': 'image/svg+xml', '.csv': 'text/csv', '.webp': 'image/webp', '.jpg': 'image/jpeg', '.png': 'image/png', '.woff2': 'font/woff2' }
const server = createServer(async (ask, reply) => {
  const path = normalize(decodeURIComponent(new URL(ask.url, 'http://x').pathname))
  try {
    if (!path.startsWith('/earthquakes/')) throw new Error('Outside the site')
    const file = path.slice('/earthquakes/'.length) || 'index.html'
    const body = await readFile(join(site, file))
    reply.writeHead(200, { 'content-type': types[extname(file)] ?? 'application/octet-stream' }).end(body)
  } catch {
    reply.writeHead(404).end()
  }
})
await new Promise((done) => server.listen(0, '127.0.0.1', done))
const home = `http://127.0.0.1:${server.address().port}/earthquakes/`

const chrome = [
  process.env.CHROME,
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
  '/usr/bin/chromium-browser',
].find((path) => path && existsSync(path))
if (!chrome) throw new Error('No Chrome found. Name one with CHROME=/path/to/chrome.')
const profile = await mkdtemp(join(tmpdir(), 'live-card-'))
const browser = spawn(chrome, ['--headless=new', '--remote-debugging-port=0', '--no-first-run', '--no-default-browser-check', '--disable-background-networking', '--disable-breakpad', '--disable-crash-reporter', '--disable-renderer-backgrounding', '--disable-backgrounding-occluded-windows', '--disable-background-timer-throttling', '--enable-unsafe-swiftshader', '--hide-scrollbars', `--user-data-dir=${profile}`, 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] })
const address = await new Promise((done, fail) => {
  let said = ''
  browser.stderr.on('data', (part) => {
    said += part
    const found = said.match(/ws:\/\/\S+/)
    if (found) done(found[0])
  })
  browser.on('exit', () => fail(new Error('Chrome did not start\n' + said)))
})

/** The Chrome DevTools Protocol, as far as this check needs it. */
const socket = new WebSocket(address)
await new Promise((done) => (socket.onopen = done))
const waiting = new Map()
const listeners = new Set()
let last = 0
const send = (method, params = {}, sessionId) =>
  new Promise((done, fail) => {
    waiting.set(++last, { done, fail })
    socket.send(JSON.stringify({ id: last, method, params, sessionId }))
  })
socket.onmessage = ({ data }) => {
  const message = JSON.parse(data)
  if (message.id) {
    const { done, fail } = waiting.get(message.id)
    waiting.delete(message.id)
    if (message.error) fail(new Error(message.error.message))
    else done(message.result)
  } else for (const hear of listeners) hear(message)
}

/** Runs in the page before its own code. The clock starts at the same moment
 * on each visit, and `skip` moves it on without waiting. */
const setup = (start, holdFeed) => {
  // In the slow-answer visit, release the feed with answer() even if turning
  // every screen takes longer than the real network timeout.
  if (holdFeed) {
    const fetch = globalThis.fetch
    globalThis.fetch = (url, options) =>
      new URL(url, location.href).hostname === 'earthquake.usgs.gov' ? fetch(url, { ...options, signal: null }) : fetch(url, options)
  }
  const Real = Date
  const began = performance.now()
  let ahead = 0
  const now = () => start + ahead + performance.now() - began
  globalThis.Date = class extends Real {
    constructor(...given) {
      super(...(given.length ? given : [now()]))
    }
    static now = now
  }
  globalThis.skip = (ms) => {
    ahead += ms
    document.dispatchEvent(new Event('visibilitychange'))
  }
  /** The part of an element that nothing hides, as a share of its area. */
  globalThis.seen = (el) => {
    if (!el?.checkVisibility()) return 0
    const box = el.getBoundingClientRect()
    let [left, top, right, bottom] = [Math.max(0, box.left), Math.max(0, box.top), Math.min(innerWidth, box.right), Math.min(innerHeight, box.bottom)]
    for (let e = el.parentElement; e; e = e.parentElement) {
      if (getComputedStyle(e).overflowY === 'visible') continue
      const clip = e.getBoundingClientRect()
      ;[left, top, right, bottom] = [Math.max(left, clip.left), Math.max(top, clip.top), Math.min(right, clip.right), Math.min(bottom, clip.bottom)]
    }
    if (right <= left || bottom <= top) return 0
    // Something may also lie on top. Corners are left out, as many are round.
    const spots = [[0.5, 0.5], [0.04, 0.5], [0.96, 0.5], [0.5, 0.2], [0.5, 0.8]]
    const hit = spots.filter(([x, y]) => el.contains(document.elementFromPoint(left + x * (right - left), top + y * (bottom - top))))
    return (((right - left) * (bottom - top)) / (box.width * box.height)) * (hit.length / spots.length)
  }
}

/** Open the site once, with its own made-up USGS. `week` and `month` say
 * whether its two feeds answer: true, false, or 'slow' until `answer`. */
async function visit({ size, feed = 'busy', week = true, month = true, calm = false, insets, hash = '' }) {
  const { browserContextId } = await send('Target.createBrowserContext')
  const { targetId } = await send('Target.createTarget', { url: 'about:blank', browserContextId })
  const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
  const call = (method, params) => send(method, params, sessionId)
  const errors = []
  const wrong = []
  const usgs = { week, month, asked: 0 }
  const held = []
  const give = async (requestId, works) => {
    if (!works) return call('Fetch.failRequest', { requestId, errorReason: 'ConnectionFailed' })
    const body = Buffer.from(csv(feeds[feed], clock)).toString('base64')
    const responseHeaders = [{ name: 'access-control-allow-origin', value: '*' }, { name: 'content-type', value: 'text/csv' }]
    return call('Fetch.fulfillRequest', { requestId, responseCode: 200, responseHeaders, body })
  }
  const hear = async ({ method, params, sessionId: from }) => {
    if (from !== sessionId) return
    if (method === 'Runtime.exceptionThrown') errors.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text)
    if (method !== 'Fetch.requestPaused') return
    const { requestId, request } = params
    const { host, pathname } = new URL(request.url)
    if (host !== 'earthquake.usgs.gov') {
      errors.push('Asked ' + host)
      return call('Fetch.failRequest', { requestId, errorReason: 'BlockedByClient' })
    }
    usgs.asked++
    const works = pathname.includes('summary') ? usgs.week : usgs.month
    if (works === 'slow') held.push(requestId)
    else await give(requestId, works)
  }
  listeners.add(hear)
  const js = async (code) => {
    const { result, exceptionDetails } = await call('Runtime.evaluate', { expression: code, awaitPromise: true, returnByValue: true })
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text)
    return result.value
  }
  const page = {
    usgs,
    js,
    call,
    answer: () => {
      usgs.week = usgs.month = true
      return Promise.all(held.splice(0).map((id) => give(id, true)))
    },
    async size([width, height]) {
      page.label = `${width}×${height}`
      page.phone = Math.min(width, height) < 600
      await call('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: page.phone ? 2 : 1, mobile: page.phone })
      await call('Emulation.setTouchEmulationEnabled', { enabled: page.phone, maxTouchPoints: 5 })
      await page.settle()
    },
    /** Wait for the next frames, and for cards that are still opening. */
    settle: () =>
      js(`(async () => {
        const frame = () => new Promise(requestAnimationFrame)
        await frame()
        await frame()
        const moving = [...document.querySelectorAll('.side, #now-body, #notice-body, #odds-list li')].flatMap((e) => e.getAnimations())
        await Promise.allSettled(moving.map((a) => a.finished))
        await frame()
      })()`),
    async until(code, about = code) {
      for (let i = 0; i < 300; i++) {
        if (await js(code)) return
        await sleep(100)
      }
      throw new Error(`${page.label}: still waiting for ${about}`)
    },
    /** Press the middle of an element with a finger or a mouse. */
    async press(selector) {
      const spot = await js(`(() => { const b = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2] })()`)
      await page.tap(...spot)
    },
    async tap(x, y) {
      if (page.phone) {
        await call('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x, y }] })
        await call('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
      } else for (const type of ['mousePressed', 'mouseReleased']) await call('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 })
      await sleep(50)
      await page.settle()
    },
    async key(key, shift = false) {
      const code = { Tab: 9, Enter: 13, Escape: 27, ArrowLeft: 37, ArrowRight: 39 }[key]
      for (const type of ['keyDown', 'keyUp']) await call('Input.dispatchKeyEvent', { type, key, code: key, windowsVirtualKeyCode: code, modifiers: shift ? 8 : 0, ...(key === 'Enter' && type === 'keyDown' ? { text: '\r' } : {}) })
      await sleep(60)
    },
    async shot(name) {
      if (!shots) return
      await mkdir(shots, { recursive: true })
      const { data } = await call('Page.captureScreenshot', { format: 'png' })
      await writeFile(join(shots, name + '.png'), Buffer.from(data, 'base64'))
    },
    expect(ok, words) {
      if (ok) return
      wrong.push(`${page.label}: ${words}`)
    },
    /** Returns what was wrong. */
    async close() {
      for (const error of errors) page.expect(false, error.split('\n')[0])
      listeners.delete(hear)
      await send('Target.disposeBrowserContext', { browserContextId })
      return wrong
    },
  }
  await call('Page.enable')
  await call('Runtime.enable')
  await call('Fetch.enable', { patterns: [{ urlPattern: 'https://*' }] })
  await call('Emulation.setTimezoneOverride', { timezoneId: 'UTC' })
  await call('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: calm ? 'reduce' : 'no-preference' }] })
  if (insets) await call('Emulation.setSafeAreaInsetsOverride', { insets })
  await call('Page.addScriptToEvaluateOnNewDocument', { source: `(${setup})(${clock}, ${week === 'slow' && month === 'slow'})` })
  await page.size(size)
  await call('Page.navigate', { url: home + hash })
  await page.until(`document.body?.classList.contains('ready')`, 'the globe')
  return page
}

const look = `(() => {
  const all = (q) => [...document.querySelectorAll(q)]
  const share = (q) => Math.min(...all(q).map(seen), all(q).length ? 1 : 0)
  const shown = (q) => all(q).some((e) => e.checkVisibility())
  const first = '#odds-list li:first-child '
  let free = 0
  for (let x = 1; x < 20; x++) for (let y = 1; y < 20; y++) free += document.elementFromPoint((x * innerWidth) / 20, (y * innerHeight) / 20)?.id === 'globe'
  return {
    first: Math.min(share(first + 'b'), share(first + 'strong'), share(first + 'small:not(.about)')),
    care: share('#odds-care b'), link: share('#odds-care a'), note: share('#odds-note'), tabs: share('#now-tabs button'), tour: share('#tour'),
    tall: innerHeight >= 900, week: shown('#now-drum') && shown('.now-day'),
    status: share('#now-status'), says: document.querySelector('#now-status').textContent, retry: share('#now-status button'),
    replay: share('#replay'), replayShown: shown('#replay'),
    covered: ['#region', '#mobile', '#play', '#speed', '.histogram', '#notice-short', '#now-latest', '.map-buttons button', '#quakes', '#live-quakes']
      .flatMap((q) => all(q).filter((e) => e.checkVisibility() && seen(e) < 1).map((e) => q + ' (' + seen(e).toFixed(2) + ')')),
    aboveTimeline: document.querySelector('#now-body').getBoundingClientRect().bottom <= document.querySelector('.timeline').getBoundingClientRect().top,
    free: free / 361, off: document.querySelector('#now').classList.contains('off'),
  }
})()`
const name = ([w, h]) => `${w}x${h}`
const full = (share) => share > 0.99

/** The open card says what it has to, and leaves the rest of the page alone. */
async function readable(page, { list = true, off = false } = {}) {
  const at = await page.js(look)
  if (list) {
    page.expect(full(at.first), `the first place is ${Math.round(100 * at.first)}% visible`)
    page.expect(full(at.care), `"Odds, not warnings" is ${Math.round(100 * at.care)}% visible`)
    for (const part of ['note', 'tabs', 'tour', 'link']) page.expect(full(at[part]), `${part} is ${Math.round(100 * at[part])}% visible`)
    if (at.tall) page.expect(at.week && full(at.status), 'the week strip, daily count or USGS note is missing')
    page.expect(off || at.replayShown, 'the replay button is missing')
    page.expect(!at.replayShown || full(at.replay), 'the replay button is cut off')
  }
  page.expect(at.off === off, `the card ${at.off ? 'reports an outage' : 'does not report the outage'}`)
  if (off) {
    page.expect(full(at.status) && at.says.startsWith('USGS did not answer.'), `the outage message is ${Math.round(100 * at.status)}% visible`)
    page.expect(full(at.retry), `"Try again" is ${Math.round(100 * at.retry)}% visible`)
  }
  page.expect(!at.covered.length, `covered: ${at.covered.join(', ')}`)
  page.expect(at.aboveTimeline, 'the Live card overlaps the timeline')
  page.expect(at.free > 0.1, `only ${Math.round(100 * at.free)}% of the screen is left for the globe`)
}
const isOpen = (page) => page.js(`document.querySelector('#now').classList.contains('open')`)
const open = async (page) => (await isOpen(page)) || page.press('#now-latest')
/** Turn and resize the screen with the card open. */
async function turn(page, state, says, list = sizes) {
  for (const size of list) {
    await page.size(size)
    page.expect(await isOpen(page), 'the card closed when the screen turned')
    await readable(page, says)
    await page.shot(`${name(size)}-${state}`)
  }
}
const visible = (i) => `(() => { const row = document.querySelectorAll('#odds-list button')[${i}]; return Math.min(...[...row.querySelectorAll('b, strong')].map(seen)) })()`
/** Every place can be reached with a finger and with the Tab key. */
async function reachable(page) {
  const rows = await page.js(`document.querySelectorAll('#odds-list button').length`)
  page.expect(rows === 5, `${rows} places are listed, not 5`)
  const [x, y] = await page.js(`(() => { const b = document.querySelector('#odds-list').getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2] })()`)
  // Without momentum, which would still move the list when Tab is pressed next.
  const swipe = (yDistance) => page.call('Input.synthesizeScrollGesture', { x, y, yDistance, speed: 1600, preventFling: true, gestureSourceType: page.phone ? 'touch' : 'mouse' })
  await swipe(-700)
  page.expect(full(await page.js(visible(rows - 1))), 'the last place cannot be reached by scrolling')
  await swipe(700)
  page.expect(full(await page.js(visible(0))), 'the first place does not come back')
  await page.js(`document.querySelector('#now-tabs button:last-child').focus()`)
  for (let i = 0; i < rows; i++) {
    await page.key('Tab')
    page.expect(await page.js(`document.activeElement === document.querySelectorAll('#odds-list button')[${i}]`), `Tab does not reach place ${i + 1}`)
    page.expect(full(await page.js(visible(i))), `place ${i + 1} is cut off when it has the focus`)
  }
  await page.key('Tab')
  page.expect(await page.js(`document.activeElement.matches('#odds-care a')`), 'Tab does not go on to the full forecast')
  await page.js(`document.querySelector('#odds-list').scrollTo(0, 0)`)
}
const listed = (page) => page.until(`document.querySelectorAll('#odds-list li').length === 5`, 'five places')
const noticed = (page) => page.until(`document.querySelector('#notice-short').checkVisibility() && document.querySelector('.side').getAnimations().length === 0`, 'the notice')
const angles = (page) => page.js(`['coords', 'tilt', 'turn'].map(id => {
  const el = document.getElementById(id)
  return id === 'coords' ? el.textContent : +el.value
})`)

/** The aim of the view, as the readout gives it. */
const below = (coords) => +coords.match(/(\d+) km deep/)[1]
/** Km between two readouts, along the ground and in depth. */
function apart(a, b) {
  const [p, q] = [a, b].map((text) => {
    const [lat, lon] = [...text.matchAll(/([\d.]+)°([NSEW])/g)].map(([, v, way]) => (/[SW]/.test(way) ? -v : +v))
    return { lat, lon }
  })
  const east = ((((p.lon - q.lon + 540) % 360) + 360) % 360 - 180) * Math.cos((p.lat * Math.PI) / 180)
  return Math.hypot(111 * east, 111 * (p.lat - q.lat), below(a) - below(b))
}

const visits = {
  async 'scrolling, dragging and keys on the 3D globe'() {
    const page = await visit({ size: wide[0], calm: true })
    const mouse = (type, x, y, more = {}) => page.call('Input.dispatchMouseEvent', { type, x, y, ...more })
    const wheel = async (deltaX, deltaY, modifiers = 0, x = 700, y = 405) => {
      await mouse('mouseWheel', x, y, { deltaX, deltaY, modifiers })
      await page.settle()
    }
    const drag = async (dx, dy, { button = 'left', buttons = 1, modifiers = 0 } = {}) => {
      const [x, y] = [760, 380]
      await mouse('mousePressed', x, y, { button, buttons, modifiers, clickCount: 1 })
      for (let i = 1; i <= 6; i++) await mouse('mouseMoved', x + (dx * i) / 6, y + (dy * i) / 6, { button, buttons, modifiers })
      await page.settle()
      await mouse('mouseReleased', x + dx, y + dy, { button, modifiers, clickCount: 1 })
      await page.settle()
      return angles(page)
    }
    // Small steps with pauses, as a trackpad or a Mac mouse sends them.
    // They used to stop at 4× and flatten the view instead.
    for (let i = 0; i < 12; i++) await wheel(0, -60)
    page.expect(await page.js(`document.body.classList.contains('zoomed')`), 'scrolling must reach the 3D view')
    const [, opened, heading] = await angles(page)
    page.expect(opened === 65 && heading === -28, 'scrolling on must keep the opening angles')
    await page.js(`document.getElementById('tonga-zoom').click()`)
    await page.settle()
    // The volume arrives from a worker. Until then there is no shell to find.
    const traced = () => page.until(`!document.getElementById('surface-status').textContent`, 'the fitted surface')
    await traced()
    const [center, tilt, turn] = await angles(page)
    await wheel(-40, 6)
    page.expect((await angles(page)).join() === [center, tilt, turn].join(), 'a sideways slide must leave the view alone')
    const [, lowered, turned] = await drag(80, 40)
    page.expect(turned === turn - 28 && lowered === tilt - 12, `a drag must turn and tilt, not ${turned}° and ${lowered}°`)
    const [aim] = await angles(page)
    const [same, , further] = await drag(-60, 0)
    page.expect(further === turned + 21 && apart(same, aim) < 60, 'the view must keep turning about one place')
    const [aside, level, bearing] = await drag(90, 0, { modifiers: 8 })
    page.expect(apart(aside, same) > 100 && level === lowered && bearing === further, 'Shift must move the view without turning it')
    const [back] = await drag(-90, 0, { button: 'right', buttons: 2 })
    page.expect(apart(back, same) < 40, `the right button must move it back, not ${apart(back, same)} km away`)
    const [deeper] = await drag(0, -60, { modifiers: 8 })
    page.expect(below(deeper) > below(back) + 50, 'moving up the page must go deeper')
    await page.press('#drag-move')
    const [, held, kept] = await drag(40, 0)
    page.expect(held === lowered && kept === further, 'the move button must keep the angles')
    await page.press('#drag-turn')
    // A direct link starts with no control focused, just like a pinch.
    await page.js(`document.activeElement.blur()`)
    await mouse('mouseMoved', 700, 405)
    await page.key('ArrowRight')
    await page.settle()
    page.expect((await angles(page))[2] === further - 8, 'an arrow key must turn the globe under the pointer')
    await page.key('ArrowLeft')
    await page.settle()
    const [here, , restored] = await angles(page)
    page.expect(restored === further, 'the opposite key must restore the angle')
    await page.key('ArrowRight', true)
    await page.settle()
    const [there, , unturned] = await angles(page)
    page.expect(unturned === further && apart(here, there) > 40, 'Shift+Right must move the view')
    await page.js(`document.getElementById('shell').focus()`)
    await page.key('ArrowRight', true)
    await page.settle()
    page.expect((await angles(page))[2] === further, 'a focused control must keep its arrow keys')
    await page.js(`document.activeElement.blur()`)
    await page.press('#orient')
    await page.settle()
    const [, upright, north] = await angles(page)
    page.expect(upright === 65 && north === -28, 'the compass must restore the opening angles')
    // The region menu and the button lead to one view of one globe.
    await page.press('#region')
    await page.press('#locations button:nth-child(2)')
    await page.settle()
    await traced()
    const [again, ...menu] = await angles(page)
    page.expect(apart(again, center) < 1 && menu.join() === [tilt, turn].join(), 'the region menu must reach the same view of Tonga')
    page.expect(await page.js(`document.querySelectorAll('#stage #globe').length === 1 && !location.hash && !document.querySelector('header #tonga-zoom')`), 'Tonga must be a place on the globe, not a page')
    // Double-click what is drawn 120 px off center. The view then turns about it.
    const [before] = await angles(page)
    for (const clickCount of [1, 2]) {
      await mouse('mousePressed', 700, 470, { button: 'left', buttons: 1, clickCount })
      await mouse('mouseReleased', 700, 470, { button: 'left', clickCount })
    }
    await page.settle()
    const [found] = await angles(page)
    page.expect(apart(found, before) > 30, 'a double-click must center what was pressed')
    await page.shot('closer')
    // Replay cumulative angles from macOS WebKit. Chrome itself only
    // exposes trackpad slides and pinches to the page.
    const twist = async (phase, rotation) => {
      const prevented = await page.js(`(() => {
        const event = new MouseEvent('gesture${phase}', { cancelable: true, clientX: 700, clientY: 405 })
        Object.assign(event, { rotation: ${rotation}, scale: 1 })
        return !document.getElementById('globe').dispatchEvent(event)
      })()`)
      page.expect(prevented, 'the browser also handled the twist')
    }
    const yaw = (await angles(page))[2]
    await twist('start', 5)
    await twist('change', 18)
    await wheel(0, 22)
    await twist('end', 36)
    await page.settle()
    page.expect((await angles(page))[2] === yaw + 36, 'twist must include the final angle and ignore duplicate scrolling')
    // Chrome sends trackpad pinches as Ctrl+wheel.
    for (let i = 0; i < 4; i++) await wheel(0, 110, 2)
    page.expect(await page.js(`!document.body.classList.contains('zoomed')`), 'pinching out must return to the overview')
    return page
  },
  async 'touch controls below the folded card'() {
    const page = await visit({ size: upright[0], calm: true, hash: '#tonga' })
    await page.until(`document.body.classList.contains('zoomed')`, 'the tilted globe')
    const send = (type, points = []) => page.call('Input.dispatchTouchEvent', { type, touchPoints: points.map(([x, y], id) => ({ id, x, y })) })
    const pair = (y, dx, dy) => [[160 - dx, y - dy], [160 + dx, y + dy]]
    const [center, tilt, turn] = await angles(page)
    await send('touchStart', [[160, 340]])
    await send('touchMove', [[160, 360]])
    await send('touchMove', [[200, 380]])
    await send('touchEnd')
    await page.settle()
    const [, lowered, turned] = await angles(page)
    page.expect(lowered < tilt && turned < turn, 'one finger must turn and tilt')
    const [from] = await angles(page)
    await send('touchStart', pair(340, 65, 0))
    await send('touchMove', pair(400, 65, 0))
    await send('touchEnd')
    await page.settle()
    const [at, level, bearing] = await angles(page)
    page.expect(at !== from && level === lowered && bearing === turned, 'two fingers must move the view without turning it')
    await send('touchStart', pair(390, 65, 0))
    await send('touchMove', pair(390, 52, 39))
    await send('touchEnd')
    await page.settle()
    const [, angle, rotated] = await angles(page)
    page.expect(angle === level && rotated > bearing && center, 'twisting must turn')
    page.expect(!(await isOpen(page)) && await page.js(`document.querySelector('#inspect').hidden`), 'a gesture opened a card')
    await page.shot('two-finger-turn')
    return page
  },
  async 'live data with the notice'() {
    const page = await visit({ size: upright[0] })
    await listed(page)
    await noticed(page)
    await open(page)
    await turn(page, 'notice')
    for (const size of [sideways[0], sideways[1], sideways[5]]) {
      await page.size(size)
      await reachable(page)
    }
    // The globe is one press away, and a drag still turns it.
    await page.size(sideways[1])
    const where = await page.js(`document.querySelector('#coords').textContent`)
    await page.call('Input.synthesizeScrollGesture', { x: 300, y: 250, xDistance: -80, yDistance: 0, speed: 600, gestureSourceType: 'touch' })
    page.expect(!(await isOpen(page)), 'the card stays open when the globe is touched')
    page.expect((await page.js(`document.querySelector('#coords').textContent`)) !== where, 'the globe does not turn')
    // The notice opens in turn, by finger and by keyboard.
    for (const size of [...sideways, upright[0], [900, 560]]) {
      await page.size(size)
      await page.press('#notice-short')
      page.expect(full(await page.js(`Math.min(...[...document.querySelectorAll('#notice-list li:first-child :is(b, strong)')].map(seen))`)), 'the first place in the notice is cut off')
      page.expect(await page.js(`(() => { const b = document.querySelector('#notice-text').getBoundingClientRect(); return document.elementFromPoint(b.left + 9, b.top + 9)?.id === 'notice-text' })()`), '"Odds, not warnings" is cut off in the notice')
      await page.shot(`${name(size)}-notice-open`)
      await page.key('Escape')
    }
    await page.size(sideways[1])
    for (const [one, other] of [['now-latest', 'notice'], ['notice-short', 'now']]) {
      await page.js(`document.querySelector('#${one}').focus()`)
      await page.key('Enter')
      page.expect(await page.js(`!document.querySelector('#${other}').classList.contains('open')`), 'both cards are open')
    }
    return page
  },
  async 'live data without the notice, with less motion'() {
    const page = await visit({ size: sideways[0], feed: 'quiet', calm: true })
    await listed(page)
    await open(page)
    await turn(page, 'live')
    page.expect(await page.js(`!document.querySelector('#notice').checkVisibility()`), 'the notice is not hidden')
    await page.size(sideways[1])
    await reachable(page)
    page.expect((await page.js(`document.getAnimations().length`)) === 0, 'something moves')
    await page.press('[data-tab=latest]')
    page.expect(full(await page.js(`Math.min(...[...document.querySelectorAll('#now-list li:nth-child(-n + 2) :is(b, span, small)')].map(seen))`)), 'the latest earthquakes are cut off')
    await page.shot(`${name(sideways[1])}-latest`)
    await page.press('[data-tab=odds]')
    // Picking a place closes the card and marks it.
    await page.press('#odds-list li:first-child button')
    page.expect(!(await isOpen(page)), 'the card stays open over the place')
    page.expect(await page.js(`document.querySelector('#odds-list button').getAttribute('aria-pressed') === 'true'`), 'the place is not marked')
    // An automatic refresh should preserve a selection and a separate keyboard focus.
    await open(page)
    const cells = await page.js(`(() => {
      const [first, second] = document.querySelectorAll('#odds-list button')
      second.focus()
      skip(6 * 60_000)
      return [first.dataset.cell, second.dataset.cell]
    })()`)
    await page.until(`document.querySelector('#issue').textContent.includes('12:06 UTC')`, 'the next forecast')
    await page.settle()
    page.expect(await page.js(`document.querySelector('#odds-list button[aria-pressed=true]')?.dataset.cell`) === cells[0], 'refresh lost the selected place')
    page.expect(await page.js(`document.activeElement.dataset.cell`) === cells[1], 'refresh lost keyboard focus')
    return page
  },
  async 'the replay, and a notch'() {
    const page = await visit({ size: sideways[1], insets: { left: 47, right: 47 } })
    await listed(page)
    await noticed(page)
    await open(page)
    page.expect((await page.js(`document.querySelector('#now-body').getBoundingClientRect().right`)) <= sideways[1][0] - 47, 'the notch hides the chances')
    await readable(page)
    await page.press('#replay')
    page.expect(await page.js(`document.body.classList.contains('replaying')`), 'the week does not play')
    await open(page)
    page.expect(await page.js(`seen(document.querySelector('#replay')) === 1 && document.querySelector('#replay').textContent.trim() === 'Stop'`), 'the replay cannot be stopped')
    page.expect(await page.js(`getComputedStyle(document.querySelector('#now-odds')).opacity < 0.5`), 'the odds do not step back')
    await page.shot(`${name(sideways[1])}-replay`)
    await page.press('#replay')
    page.expect(await page.js(`!document.body.classList.contains('replaying')`), 'the replay does not stop')
    return page
  },
  async 'failure at startup, then a retry'() {
    const page = await visit({ size: sideways[0], week: false, month: false })
    await page.until(`document.querySelector('#now').classList.contains('off')`, 'the outage')
    await page.until(`document.querySelector('#now').classList.contains('archived')`, 'the archive')
    for (const size of [sideways[1], [1280, 500], upright[0]]) {
      await page.size(size)
      page.expect(await page.js(`(() => {
        const stamp = document.querySelector('#odds-stamp')
        const box = stamp.getBoundingClientRect()
        return stamp.checkVisibility() && stamp.textContent.includes('Archive') && stamp.textContent.includes('Odds only')
          && box.top >= 0 && box.bottom <= document.querySelector('.timeline').getBoundingClientRect().top
      })()`), 'the map hides the archive date or caveat')
    }
    await open(page)
    await turn(page, 'down-at-start', { list: false, off: true })
    await page.size(sideways[1])
    const { asked } = page.usgs
    await page.press('#now-status button')
    page.expect(page.usgs.asked > asked, '"Try again" does not ask USGS')
    await readable(page, { list: false, off: true })
    await page.answer()
    await page.press('#now-status button')
    await listed(page)
    await page.settle()
    await turn(page, 'after-retry', {}, [sideways[1], sideways[0], upright[0]])
    return page
  },
  async 'failure mid-visit, then a retry'() {
    const page = await visit({ size: upright[0] })
    await listed(page)
    await noticed(page)
    await open(page)
    page.usgs.week = page.usgs.month = false
    await page.js(`skip(${minute + 1000})`)
    await page.until(`document.querySelector('#now').classList.contains('off')`, 'the outage')
    await turn(page, 'down', { off: true })
    await page.size(sideways[0])
    await reachable(page)
    // Odds more than an hour old are not shown, and the card must say why.
    await page.js(`skip(${1.1 * hour})`)
    await page.until(`!document.querySelector('#odds-list li')`, 'the old odds to go')
    for (const size of [sideways[0], sideways[1], sideways[5], upright[0]]) {
      await page.size(size)
      await readable(page, { list: false, off: true })
      page.expect(full(await page.js(`seen(document.querySelector('#odds-note'))`)), 'nothing says why the odds are gone')
      await page.shot(`${name(size)}-down-an-hour`)
    }
    // The weekly notice lasts three hours. Its open panel must not hide
    // the Live button after the places in the notice have gone.
    await page.press('#notice-short')
    page.expect(await page.js(`document.querySelector('#notice').classList.contains('open')`), 'the notice did not open during the outage')
    await page.js(`skip(${2.1 * hour})`)
    await page.until(`document.querySelector('#notice').dataset.kind === 'failed'`, 'the notice to expire')
    page.expect(full(await page.js(`seen(document.querySelector('#now-latest'))`)), 'the expired notice hides Live')
    await open(page)
    await readable(page, { list: false, off: true })
    await page.answer()
    await page.press('#now-status button')
    await listed(page)
    await page.settle()
    await turn(page, 'after-retry-mid', {}, [sideways[0], sideways[1]])
    return page
  },
  async 'a slow first answer'() {
    const page = await visit({ size: sideways[0], week: 'slow', month: 'slow' })
    await open(page)
    for (const size of sizes) {
      await page.size(size)
      const at = await page.js(look)
      page.expect(full(at.status) && at.says === 'Asking USGS…', 'the card is blank while it waits')
    }
    await page.answer()
    await listed(page)
    await page.size(sideways[1])
    await readable(page)
    return page
  },
}

// Fewer at a time on a small machine, so that it does not fall behind.
const left = Object.entries(visits).filter(([about]) => new RegExp(only).test(about))
let problems = 0
async function work() {
  for (let next; (next = left.shift()); ) {
    const [about, go] = next
    const wrong = await go().then((page) => page.close(), (error) => [error.message])
    problems += wrong.length
    console.log([(wrong.length ? '✗ ' : '✓ ') + about, ...wrong].join('\n    '))
  }
}
await Promise.all(Array.from({ length: Math.max(2, Math.floor(availableParallelism() / 4)) }, work))
console.log(problems ? `${problems} problems` : `The Live card holds at ${sizes.length} sizes.`)
socket.close()
const gone = new Promise((done) => browser.on('exit', done))
browser.kill()
await gone
// A helper that outlives Chrome would hold this open, and Node with it.
browser.stderr.destroy()
server.close()
await rm(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 })
process.exitCode = problems ? 1 : 0
