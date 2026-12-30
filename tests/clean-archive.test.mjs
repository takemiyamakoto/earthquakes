import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { test } from 'node:test'
import { hash, verify } from '../scripts/clean-lock.mjs'
import { controls, names, staticNames } from '../scripts/novel-controls.mjs'
import { inputs } from '../scripts/score-clean.mjs'
import { day } from '../src/feed.ts'
import { firstIssue } from '../src/learning.ts'
import { end } from '../src/novel-replay.ts'
import { Cells } from '../src/outlook.ts'

const json = (name) => JSON.parse(readFileSync('public/data/' + name + '.json'))
const archive = json('clean-score')
const { scores, comparisons, years, allFirst, unpinned, flips, selected } = archive
const cells = new Cells(240)
const close = (a, b) => assert(Math.abs(a - b) < 1e-10, [a, b].join(' vs '))
const pinned = (z) => z === 5 || z === 10 || z === 33 || z === 35 || (z >= 100 && z % 50 === 0)

// Derive the labels independently of any cached scoring rows. Keep the
// first report even when its depth excludes the whole cell-month.
const rows = readFileSync('data/catalog.csv', 'utf8')
  .trim()
  .split(/\r?\n/)
  .slice(1)
  .map((line) => {
    const [id, date, y, x, z] = line.split(',', 5)
    return { id, time: Date.parse(date), issue: date.slice(0, 10), cell: cells.index(+y, +x), depth: +z }
  })
  .filter((e) => e.time >= firstIssue && e.time < end)
  .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
const groups = Map.groupBy(rows, (e) => e.issue.slice(0, 7) + '/' + e.cell)
const first = [...groups.values()].map((group) => group[0])
const targets = first.filter((e) => e.depth !== 10)
const exact = new Set(rows.filter((e) => e.depth === 10).map((e) => e.id))

test('the sealed first-event model uses only pre-replay training and agreed scoring populations', () => {
  verify()
  assert.equal(archive.lock, hash('public/data/clean-lock.json'))
  const m = json('clean-model')
  assert.equal(m.historySha256, json('novel-model').trainingHistory)
  assert.equal(m.labelsSha256, json('response-model').trainingFiles['geometry.csv'])
  assert.deepEqual(Object.keys(m.validation.years), ['2016', '2018', '2020', '2022'])
  assert.equal(m.validation.fits[m.name].count, 19650)
  assert.equal(m.validation.total[m.name].events, 9857)
  assert.equal(m.count, m.validation.fits[m.name].count + m.validation.total[m.name].events)
  assert.equal(archive.issues, (end - firstIssue) / day)
  assert.equal(selected, Math.ceil(0.05 * cells.n))
  assert.equal(archive.events, rows.length)
  assert.equal(allFirst.events, first.length)
  assert.equal(scores.events, targets.length)
  assert.equal(unpinned.events, targets.filter((e) => !pinned(e.depth)).length)
  assert.deepEqual(
    [archive.events, allFirst.events, scores.events, unpinned.events],
    [6382, 4175, 2348, 2198],
  )
  for (const y of [2024, 2025])
    assert.equal(years[y].events, targets.filter((e) => e.issue.startsWith(String(y))).length)
})

test('paired changes, misses, year totals and shape switches reconcile on the filtered sample', () => {
  const methods = Object.keys(scores).filter((k) => k !== 'events')
  assert.deepEqual(Object.keys(comparisons).sort(), methods.filter((k) => k !== 'clean').sort())
  for (const k of methods) {
    const a = years[2024],
      b = years[2025]
    assert.equal(scores[k].hits, a[k].hits + b[k].hits)
    close(scores[k].log, (a[k].log * a.events + b[k].log * b.events) / scores.events)
    for (const group of [a, b, allFirst, scores, unpinned]) {
      assert(Number.isFinite(group[k].log) && group[k].log < 0)
      assert(Number.isInteger(group[k].hits) && group[k].hits >= 0 && group[k].hits <= group.events)
    }
    assert(unpinned[k].hits <= scores[k].hits && scores[k].hits <= allFirst[k].hits)
    if (k === 'clean') continue
    const c = comparisons[k]
    assert.equal(c.gained - c.lost, scores.clean.hits - scores[k].hits)
    assert(c.gained <= scores.events - scores[k].hits && c.lost <= scores.events - scores.clean.hits)
    for (const range of [c.log, c.hitRate]) assert(range.every(Number.isFinite) && range[0] <= range[1])
  }
  for (const side of ['gained', 'lost'])
    assert.equal(flips.filter((e) => e.change === side).length, comparisons.off[side])
  for (const e of flips) {
    assert(targets.some((t) => t.id === e.id && t.cell === e.cell && t.issue === e.issue))
    assert.equal(e.rank <= selected, e.change === 'gained')
    assert.equal(e.otherRank <= selected, e.change === 'lost')
    assert.equal(e.logRatio > e.logCut, e.change === 'gained')
  }
  assert.equal(scores.clean.hits, 2261)
  assert.equal(comparisons.refitted.lost, 1)
  assert.equal(comparisons.refitted.gained, 0)
  assert.equal(scores.clean.hits, scores.staticUpdate.hits)
})

test('conditional controls agree with earlier replays, fixed maps and the depth sensitivity audit', () => {
  const previous = json('novel-score').eligible.scores
  const refs = {
    ...previous,
    joint: previous.coupled,
    two: previous.novel,
    twoOff: previous.still,
    jointOff: json('novel-paired').eligible.scores.still,
  }
  for (const key of [...names, 'joint', 'two', 'twoOff', 'jointOff', 'largeOnly']) {
    assert.equal(allFirst[key].hits, refs[key].hits)
    close(allFirst[key].log, refs[key].log)
  }
  const audit = json('clean-audit').groups.firstWithoutTen.eligible
  assert.equal(scores.joint.hits, audit.hits)
  assert.equal(scores.jointOff.hits, audit.fixedHits)
  close(scores.joint.log - scores.jointOff.log, audit.conditional)
  assert.deepEqual(Object.keys(archive.staticEligible), Object.keys(archive.staticOriginal))
  assert.equal(Object.keys(archive.staticEligible).length, 67)
  for (const key of staticNames)
    assert.deepEqual(scores[key], archive.staticEligible[key === 'stableMuted' ? 'muted' : key])
  // A full development checkout also has the earlier event-level controls.
  if (!existsSync('.cache/footprint/novel/controls.json')) return
  const byId = new Map(controls().map((e) => [e.id, e]))
  for (const [s, events] of [
    [scores, targets],
    [unpinned, targets.filter((e) => !pinned(e.depth))],
  ]) {
    for (const key of names) {
      assert.equal(
        s[key].hits,
        events.reduce((n, e) => n + byId.get(e.id).hitFirst[key], 0),
      )
      close(s[key].log, events.reduce((n, e) => n + byId.get(e.id).logFirst[key], 0) / events.length)
    }
  }
})

test('offline worker masks earlier days only, scores the Mexico gain and rewinds without future labels', async (t) => {
  const saved = Object.getOwnPropertyDescriptor(globalThis, 'self')
  t.after(() => {
    if (saved) Object.defineProperty(globalThis, 'self', saved)
    else delete globalThis.self
  })
  let response
  globalThis.self = {
    postMessage(value) {
      response = value
    },
  }
  await import('../src/learning.worker.ts')
  const send = (data) => {
    response = undefined
    self.onmessage({ data })
    assert.notEqual(response?.type, 'error', response?.message)
    return response
  }
  const { catalog, base, fit, model, small, prior, clean } = inputs()
  assert(catalog.every((e) => !('depth' in e)))
  function start(events) {
    send({ type: 'start', catalog: events })
    send({ type: 'novel', base, fit, model, small, prior, clean })
  }
  const lookup = (s, id) => s.events.find((e) => e.id === id)
  function map(time, arm = 'novel') {
    const s = send({ type: 'map', id: 1, time, arm })
    const iso = new Date(time).toISOString().slice(0, 10)
    const earlier = rows.filter((e) => e.issue.slice(0, 7) === iso.slice(0, 7) && e.time < time)
    const blocked = new Set(earlier.map((e) => e.cell))
    assert.equal(s.novel.excluded, blocked.size)
    assert(s.novel.filtered)
    assert.equal(
      s.selected.reduce((sum, x) => sum + x, 0),
      selected,
    )
    for (const i of blocked) assert.equal(s.selected[i], 0)
    const visible = s.events.filter((e) => e.first && !exact.has(e.id))
    assert.deepEqual(
      visible.map((e) => e.id),
      targets.filter((e) => e.issue === iso).map((e) => e.id),
    )
    assert(s.events.every((e) => Number.isFinite(e.shapeLog) && e.hit === e.rank <= selected))
    return s
  }
  start(catalog)
  const jan = map(firstIssue)
  assert(lookup(jan, 'us6000m0xj').first && exact.has('us6000m0xj'))
  assert(!lookup(jan, 'us6000m33v').first && !exact.has('us6000m33v'))
  assert.equal(lookup(map(firstIssue + day), 'us6000m12f'), undefined)
  const gain = flips.find((e) => e.id === 'us7000px7i')
  const time = Date.parse(gain.issue)
  const on = map(time),
    off = map(time, 'still')
  const hit = lookup(on, gain.id),
    miss = lookup(off, gain.id)
  assert(hit.first && hit.hit && !miss.hit)
  assert(on.novel.peak > 0 && off.novel.peak === 0 && off.geometry.theta.every((x) => x === 0))
  assert.deepEqual([hit.rank, hit.otherRank, miss.rank, miss.otherRank], [3553, 3673, 3673, 3553])
  close(hit.shapeLog, gain.logRatio)
  close(miss.shapeLog, gain.logRatio)
  map(end - day)
  assert.deepEqual(map(time).selected, on.selected)
  assert.deepEqual(map(firstIssue).events, jan.events)
  // Withhold all M4.8+ labels from midnight onward. Both the selected
  // area and the shape coefficients must match before and after removal.
  start(catalog.filter((e) => e.time < time))
  const before = send({ type: 'map', id: 2, time, arm: 'novel' })
  assert.equal(before.events.length, 0)
  assert.deepEqual(before.selected, on.selected)
  assert.deepEqual(before.geometry.theta, on.geometry.theta)
})
