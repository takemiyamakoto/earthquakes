// Retrospective only. Replay the two locked maps and hold the initial
// displacement constant to isolate the effect of subsequent refreshes.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { promisify } from 'node:util'
import { position } from './clean-audit.mjs'
import { hash, verify } from './clean-lock.mjs'
import { inputs, totals, paired } from './score-clean.mjs'
import { day } from '../src/feed.ts'
import { firstIssue, mask } from '../src/learning.ts'
import { stride } from '../src/novel.ts'
import { end } from '../src/novel-replay.ts'
import { scale } from '../src/novel-geometry.ts'
import { small } from '../src/novel-small.ts'
import { calibration, contrast, scoreMap } from '../src/clean-geometry.ts'
import { cleanReplay } from '../src/clean-replay.ts'

const source = 'public/data/clean-score.json'
const original = JSON.parse(readFileSync(source))
const { selected, issues } = original
const jobs = 4
const sum = (a, f) => a.reduce((s, x) => s + f(x), 0)
const count = (a, f) => a.filter(f).length
const cut = (p, m) => m.reduce((v, a, i) => (a ? Math.min(v, p[i]) : v), Infinity)
const near = (x, y) => assert(Math.abs(x - y) < 1e-11)

// Outside the patch footprint both arms have zero shape correction.
// The common ratio there removes normalization from all local changes.
export function normalization(p, q, mass) {
  let ratio
  for (let i = 0; i < p.length; i++) {
    if (mass[i] || !q[i]) continue
    ratio ??= p[i] / q[i]
    near(p[i] / q[i], ratio)
  }
  assert(ratio > 0)
  return ratio
}

export function margins(p, q, i, ratio, cutP, cutQ) {
  const local = Math.log(p[i] / q[i] / ratio),
    threshold = Math.log(cutP / cutQ / ratio)
  const before = Math.log(q[i] / cutQ),
    after = Math.log(p[i] / cutP)
  near(after - before, local - threshold)
  return {
    before,
    after,
    local,
    threshold,
    staticRank: position(q, i),
    rollingRank: position(p, i),
    localRank: position(q, i, p[i] / ratio),
    peersRank: position(p, i, q[i] * ratio),
  }
}

function chunk(job) {
  verify()
  assert.equal(hash('public/data/clean-lock.json'), original.lock)
  assert.equal(firstIssue + issues * day, end)
  const { cells, base, fit, catalog, model, small: bytes, prior, clean } = inputs()
  const trial = cleanReplay(cells, base, fit, catalog, model, bytes, prior, clean)
  const mass = contrast(cells, fit).mass
  // Fold the already weighted first issue into one direction. The level
  // features, activity map and eligibility still change every midnight.
  const basis = calibration(cells, fit, new Float32Array(clean.reporting), base)
  const theta = trial.snapshot(firstIssue).geometry.theta
  const columns = basis.period([theta, new Float64Array(theta.length)])
  const rule = { ...clean.rule.model, shape: [0, 0, 0, 0, 0, 0, 1 / scale, 1 / scale, 1 / scale, 0, 0, 0] }
  const ten = new Set(
    readFileSync('data/catalog.csv', 'utf8')
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .filter((r) => +r.split(',', 5)[4] === 10)
      .map((r) => r.split(',', 1)[0]),
  )
  const reports = catalog
    .filter((e) => e.time >= firstIssue && e.time < end)
    .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  const byDay = Map.groupBy(reports, (e) => Math.floor((e.time - firstIssue) / day))
  const byCell = Map.groupBy([...reports, ...small(bytes)], (e) => cells.index(e.lat, e.lon))
  const rows = [],
    daily = []
  for (let d = Math.floor((job * issues) / jobs); d < Math.floor(((job + 1) * issues) / jobs); d++) {
    const time = firstIssue + d * day
    const { p, seen, since, checks } = trial.snapshot(time)
    const { staticUpdate: q, jointOff } = checks()
    const held = scoreMap(basis, columns, jointOff, rule)
    const a = mask(p),
      b = mask(q),
      c = mask(held)
    const ratio = normalization(p, q, mass)
    const cutP = cut(p, a),
      cutQ = cut(q, b)
    let entered = 0,
      exited = 0,
      vsHeld = 0,
      n = 0
    for (let i = 0; i < cells.n; i++) {
      if (d < stride) near(p[i], held[i])
      if (a[i] && !b[i]) entered++
      if (!a[i] && b[i]) exited++
      if (a[i] && !c[i]) vsHeld++
      n += a[i]
    }
    assert.equal(n, selected)
    assert.equal(entered, exited)
    daily.push({ entered, vsHeld })
    for (const { id, lat, lon, mag } of byDay.get(d) ?? []) {
      const i = cells.index(lat, lon)
      if (seen.has(i)) continue
      seen.add(i)
      const priorSince = byCell.get(i).filter((e) => e.time >= since && e.time < time)
      const m = margins(p, q, i, ratio, cutP, cutQ)
      assert.equal(m.staticRank <= selected, !!b[i])
      assert.equal(m.rollingRank <= selected, !!a[i])
      rows.push({
        id,
        issue: new Date(time).toISOString().slice(0, 10),
        cell: i,
        lat,
        lon,
        mag,
        ten: ten.has(id),
        lag: (time - since) / day,
        priorSince: priorSince.length,
        supported: !!mass[i],
        hit: { clean: a[i], staticUpdate: b[i], held: c[i] },
        log: { clean: Math.log(p[i]), staticUpdate: Math.log(q[i]), held: Math.log(held[i]) },
        ...m,
      })
    }
  }
  return { rows, daily }
}

export function summarize(rows) {
  if (!rows.length) return { events: 0 }
  const ordered = rows.map((r) => Math.abs(r.local)).sort((a, b) => a - b)
  const mean = (f) => sum(rows, f) / rows.length
  return {
    events: rows.length,
    hits: sum(rows, (r) => r.hit.clean),
    unsupported: count(rows, (r) => !r.supported),
    priorSince: count(rows, (r) => r.priorSince > 0),
    localUp: count(rows, (r) => r.local > 1e-12),
    localDown: count(rows, (r) => r.local < -1e-12),
    medianAbsLocal: ordered[Math.floor(ordered.length / 2)],
    maxAbsLocal: ordered.at(-1),
    meanLocal: mean((r) => r.local),
    meanThreshold: mean((r) => r.threshold),
    meanLogGain: mean((r) => r.log.clean - r.log.staticUpdate),
    rankUp: count(rows, (r) => r.rollingRank < r.staticRank),
    rankDown: count(rows, (r) => r.rollingRank > r.staticRank),
    localOnlyFlips: count(rows, (r) => r.localRank <= selected !== !!r.hit.staticUpdate),
    peersOnlyFlips: count(rows, (r) => r.peersRank <= selected !== !!r.hit.staticUpdate),
    marginUp: count(rows, (r) => r.after > r.before + 1e-12),
    minAbsBefore: Math.min(...rows.map((r) => Math.abs(r.before))),
    minAbsAfter: Math.min(...rows.map((r) => Math.abs(r.after))),
  }
}

async function main() {
  const results = await Promise.all(
    Array.from({ length: jobs }, async (_, j) =>
      JSON.parse(
        (
          await promisify(execFile)(process.execPath, [process.argv[1], 'chunk', String(j)], {
            maxBuffer: 5e6,
          })
        ).stdout,
      ),
    ),
  )
  const all = results.flatMap((x) => x.rows),
    daily = results.flatMap((x) => x.daily)
  const rows = all.filter((r) => !r.ten),
    scores = totals(rows),
    allFirst = totals(all)
  for (const k of ['clean', 'staticUpdate']) {
    assert.deepEqual(scores[k], original.scores[k])
    assert.deepEqual(allFirst[k], original.allFirst[k])
  }
  assert.equal(scores.events, original.scores.events)
  assert.equal(allFirst.events, original.allFirst.events)
  assert.deepEqual(paired(rows, 'staticUpdate'), original.comparisons.staticUpdate)
  const hits = rows.filter((r) => r.hit.staticUpdate),
    misses = rows.filter((r) => !r.hit.staticUpdate)
  const out = {
    hashes: Object.fromEntries(
      [source, 'public/data/clean-lock.json', 'scripts/rolling-audit.mjs', 'scripts/clean-audit.mjs'].map(
        (f) => [f, hash(f)],
      ),
    ),
    issues,
    selected,
    stride,
    periods: Math.ceil(issues / stride),
    replaced: sum(daily, (d) => d.entered),
    maxDaily: Math.max(...daily.map((d) => d.entered)),
    changedDays: count(daily, (d) => d.entered),
    replacedVsHeld: sum(daily, (d) => d.vsHeld),
    scores,
    allFirst,
    vsStatic: paired(rows, 'staticUpdate'),
    vsHeld: paired(rows, 'held'),
    allFirstVsStatic: paired(all, 'staticUpdate'),
    targets: summarize(rows),
    hits: summarize(hits),
    misses: summarize(misses),
    firstWeek: summarize(rows.filter((r) => r.lag < 7)),
    secondWeek: summarize(rows.filter((r) => r.lag >= 7)),
    nearInside: summarize(hits.filter((r) => r.staticRank > selected - 100)),
    nearOutside: summarize(misses.filter((r) => r.staticRank <= selected + 100)),
    closestInside: hits.toSorted((a, b) => b.staticRank - a.staticRank).slice(0, 3),
    closestOutside: misses.toSorted((a, b) => a.staticRank - b.staticRank).slice(0, 3),
    closestAfter: misses.toSorted((a, b) => b.after - a.after)[0],
    biggestLift: misses.toSorted((a, b) => b.local - a.local)[0],
  }
  verify()
  const file = 'public/data/rolling-audit.json',
    body = JSON.stringify(out, null, 2) + '\n'
  if (process.argv.includes('--check')) assert.equal(readFileSync(file, 'utf8'), body)
  else writeFileSync(file, body, { flag: 'wx' })
  console.table(scores)
}
if (import.meta.main) {
  if (process.argv[2] === 'chunk') process.stdout.write(JSON.stringify(chunk(Number(process.argv[3]))))
  else await main()
}
