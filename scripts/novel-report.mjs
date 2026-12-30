// Pure scoring of already-issued forecasts. No file reads or fitted parameters.
// Differences are always Novel minus the named control, with a common sample.
import assert from 'node:assert/strict'

const record = (keys, f) => Object.fromEntries(keys.map((key) => [key, f(key)]))
const sum = (rows, f) => rows.reduce((total, r) => total + f(r), 0)
const samples = ['all', 'first', 'withoutTen', 'eligible']

function select(rows, sample) {
  if (sample === 'withoutTen') return rows.filter((r) => !r.ten)
  if (sample === 'first' || sample === 'eligible') return rows.filter((r) => r.first)
  return rows
}

function summarize(rows, arms) {
  return {
    events: rows.length,
    ...record(arms, (k) => ({
      hits: sum(rows, (r) => r.hit[k]),
      log: rows.length ? sum(rows, (r) => r.log[k]) / rows.length : null,
    })),
  }
}

// Reproduce the 2,000 paired calendar-month draws in score-response.mjs.
// Block sums use the event differences before resampling. Each draw divides
// by its own sampled event count to preserve the event-weighted estimand.
function compare(months, k) {
  const blocks = months.map((rows) => [
    rows.length,
    sum(rows, (r) => r.hit.novel - r.hit[k]),
    sum(rows, (r) => r.log.novel - r.log[k]),
  ])
  let gained = 0,
    lost = 0
  for (const rows of months)
    for (const r of rows) {
      if (r.hit.novel > r.hit[k]) gained++
      if (r.hit.novel < r.hit[k]) lost++
    }
  let seed = 1241
  const hit = [],
    log = []
  for (let j = 0; j < 2000; j++) {
    let n = 0,
      h = 0,
      l = 0
    for (let m = 0; m < blocks.length; m++) {
      seed = (Math.imul(1664525, seed) + 1013904223) >>> 0
      const a = blocks[Math.floor((seed / 2 ** 32) * blocks.length)]
      n += a[0]
      h += a[1]
      l += a[2]
    }
    hit.push(h / n)
    log.push(l / n)
  }
  const interval = (a) => {
    a.sort((x, y) => x - y)
    return [a[50], a[1949]]
  }
  return { gained, lost, hitRate: interval(hit), log: interval(log) }
}

export function report(rows) {
  assert(rows.length, 'Empty novelty replay')
  const others = Object.keys(rows[0].hit).filter((k) => k !== 'novel')
  const arms = ['novel', ...others]
  assert(others.length, 'Missing controls')
  let previous = -Infinity
  const seen = new Set()
  const scored = rows.map((r) => {
    assert(Number.isSafeInteger(r.time) && r.time >= previous && r.time < Date.UTC(2027, 0))
    previous = r.time
    const month = new Date(r.time).toISOString().slice(0, 7)
    const key = month + '/' + r.cell
    assert.equal(r.first, !seen.has(key), 'First events must be chronological within each cell and month')
    seen.add(key)
    assert.equal(typeof r.ten, 'boolean')
    for (const k of arms) {
      assert(r.hit[k] === 0 || r.hit[k] === 1, 'Invalid hit for ' + k)
      assert(Number.isFinite(r.log[k]) && r.log[k] <= 0, 'Invalid log probability for ' + k)
      if (!r.first) continue
      assert(r.hitFirst[k] === 0 || r.hitFirst[k] === 1, 'Invalid eligible hit for ' + k)
      assert(Number.isFinite(r.logFirst[k]) && r.logFirst[k] <= 0, 'Invalid eligible log for ' + k)
    }
    return { ...r, month }
  })
  function subset(list, sample) {
    const selected = select(list, sample)
    // Keep the two first-event comparisons paired to exactly the same IDs.
    return sample === 'eligible'
      ? selected.map((r) => ({ month: r.month, hit: r.hitFirst, log: r.logFirst }))
      : selected
  }
  const studies = record(samples, (sample) => {
    const list = subset(scored, sample)
    const months = [...Map.groupBy(list, (r) => r.month).values()]
    return {
      scores: summarize(list, arms),
      comparisons: list.length ? record(others, (k) => compare(months, k)) : {},
    }
  })
  const years = Object.fromEntries(
    [...Map.groupBy(scored, (r) => r.month.slice(0, 4))].map(([year, list]) => [
      year,
      record(samples, (sample) => summarize(subset(list, sample), arms)),
    ]),
  )
  return { ...studies, years }
}
