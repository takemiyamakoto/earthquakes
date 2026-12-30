// Post-hoc attribution of the published adaptive/refitted disagreement.
// Recreate one issue using only its prefix. Nothing is fitted or selected here.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { position } from './clean-audit.mjs'
import { hash, verify } from './clean-lock.mjs'
import { inputs } from './score-clean.mjs'
import { dot, R, xyz } from '../src/catalog.ts'
import { day } from '../src/feed.ts'
import { firstIssue, mask } from '../src/learning.ts'
import { calibration, contrast, scoreMap } from '../src/clean-geometry.ts'
import { design, issue, occupancy, stride, width } from '../src/novel.ts'
import { field, scale } from '../src/novel-geometry.ts'
import { small } from '../src/novel-small.ts'
import { prepare, quiet } from '../src/response.ts'

const source = 'public/data/clean-switches.json'
const file = 'public/data/az-trace.json'
const total = (a) => a.reduce((x, y) => x + y, 0)
const close = (a, b) => assert(Math.abs(a - b) < 1e-11, `${a} vs ${b}`)
const iso = (t) => new Date(t).toISOString()
const levelNames = [
  'largeRegional',
  'largeLocal',
  'largeCell',
  'largeTrend',
  'smallRegional',
  'smallLocal',
  'smallCell',
  'smallTrend',
  'depthMark',
  'support',
  'rate',
  'activityContrast',
]
const directions = ['historicalLarge', 'historicalSmall', 'rollingLarge', 'rollingSmall']

// Probe each normalized patch direction with and without the target cell's
// *past* residual. A change here can come from cells on the same fitted patches.
function decompose({ cells, fit, background, reporting, rolling, rule, x, i }) {
  const historical = contrast(cells, fit)
  const recent = field(cells, fit)
  const n = cells.n
  const sum = total(background)
  return directions.map((name, j) => {
    const isRecent = j >= 2
    const counts = isRecent
      ? rolling.subarray((j - 2) * n, (j - 1) * n)
      : Float64Array.from(background, (_, k) => reporting[10 * k + 8 + j])
    const observed = counts[i],
      global = total(counts)
    const expected = (v) => (isRecent ? (v / quiet) * global : (global * v) / sum)
    const residual = Float64Array.from(background, (v, k) => {
      const e = expected(v)
      return Math.max(-3, Math.min(3, (counts[k] - e) / Math.sqrt((isRecent ? 1 : 2) + e)))
    })
    const terms = ['offset', 'slope', 'curvature'].map((component, k) => {
      const value = x[12 + 3 * j + k],
        weight = rule.shape[3 * j + k]
      return { component, value, weight, change: value * weight }
    })
    function project(error) {
      const dir = isRecent ? historical.project(recent.direction(error).theta) : historical.direction(error)
      return total(terms.map(({ weight }, k) => weight * scale * dir.projected[3 * i + k]))
    }
    const change = total(terms.map((t) => t.change))
    close(project(residual), change)
    // Zero one occupied neighbor at a time, keeping expected counts fixed.
    // These sensitivity probes do not add because directions are normalized.
    const neighbors = []
    cells.near(cells.lat[i], cells.lon[i], 155, (cell, _east, _north, km) => {
      if (cell === i || !counts[cell]) return
      const saved = residual[cell]
      residual[cell] = 0
      neighbors.push({ cell, km, observed: counts[cell], residual: saved, without: project(residual) })
      residual[cell] = saved
    })
    const own = residual[i]
    residual[i] = 0
    const peersOnly = project(residual)
    residual.fill(0)
    residual[i] = own
    const ownOnly = project(residual)
    return {
      name,
      observed,
      expected: expected(background[i]),
      residual: own,
      terms,
      change,
      peersOnly,
      ownOnly,
      neighbors,
    }
  })
}

function activity({ cells, i, time, reports, data, f }) {
  const center = xyz(cells.lat[i], cells.lon[i])
  const distance = (e) => R * Math.acos(Math.min(1, Math.max(-1, dot(center, xyz(e.lat, e.lon)))))
  const cell = (e) => cells.index(e.lat, e.lon)
  const windows = [7, 90, 365].map((days) => {
    const past = reports.filter((e) => e.time >= time - days * day)
    const within = past.filter((e) => distance(e) <= 155)
    return {
      days,
      sameCell: past.filter((e) => cell(e) === i).length,
      within155km: within.length,
      largeWithin155km: within.filter((e) => e.mag >= 4.8).length,
    }
  })
  // Identify source footprints independently of the descriptive radius.
  // The two source classes use different distance cutoffs.
  const contributors = data.days[f.t].active
    .map((j) => data.sources[j])
    .filter((s) => s.ids.includes(i))
    .map((s) => s.e)
  for (const e of reports) {
    if (e.mag >= 4.8 || e.time < time - 90 * day) continue
    cells.near(e.lat, e.lon, Math.max(155, 1.8 * cells.km), (j) => {
      if (j === i) contributors.push(e)
    })
  }
  const row = new Float64Array(width)
  f.features(i, row)
  return {
    windows,
    background: data.background[i],
    intensity: f.r[i],
    largeShare: row[12] - row[13],
    smallShare: row[13],
    sources: contributors
      .sort((a, b) => a.time - b.time)
      .map((e) => ({ time: iso(e.time), mag: e.mag, cell: cell(e), km: distance(e) })),
  }
}

function trace() {
  verify()
  const switches = JSON.parse(readFileSync(source))
  for (const [p, h] of Object.entries(switches.hashes)) assert.equal(hash(p), h)
  const old = switches.refitted.find((r) => r.id === 'us6000m4sd')
  const time = Date.parse(old.issue)
  const { cells, base, fit, catalog, model, small: bytes, prior, clean } = inputs()
  const history = catalog.filter((e) => e.time < firstIssue)
  const events = catalog.filter((e) => e.time >= firstIssue && e.time < time)
  const data = prepare(cells, base, fit, history, events, firstIssue, time)
  const reports = [
    ...history.filter((e) => e.time >= firstIssue - 365 * day),
    ...events,
    ...small(bytes).filter((e) => e.time < time),
  ].sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  const counts = Float64Array.from(new Uint8Array(prior))
  const start = design(cells, fit, data, counts, reports, model.response)
  const reporting = new Float32Array(clean.reporting)
  const basis = calibration(cells, fit, reporting, data.background)
  const f = start.frame((time - firstIssue) / day)
  const since = firstIssue + Math.floor(f.t / stride) * stride * day
  const rolling = occupancy(cells, reports, since - 365 * day, since)
  const dirs = basis.period(f.directions.slice(2).map((v) => v.theta))
  const jointOff = issue(f, model.coupled, true, true)
  const { model: rule, fixed } = clean.rule
  const refitted = scoreMap(basis, dirs, jointOff, fixed)
  const off = scoreMap(basis, dirs, jointOff, rule, true)
  const staticUpdate = scoreMap(basis, dirs, jointOff, {
    ...rule,
    shape: rule.shape.map((v, j) => (j < 6 ? v : 0)),
  })
  const adaptive = scoreMap(basis, dirs, jointOff, rule)

  // Outcome join only after all maps have been issued. No routing by depth.
  const event = catalog.find((e) => e.id === old.id)
  assert(event.time >= time && event.time < time + day)
  const i = cells.index(event.lat, event.lon)
  assert.equal(i, old.cell)
  assert(!f.seen.has(i))
  const x = new Float64Array(24)
  basis.features(i, jointOff[i], dirs, x)
  const levels = levelNames.map((name, k) => ({
    name,
    value: x[k],
    fixed: fixed.level[k],
    adaptive: rule.level[k],
    change: x[k] * (rule.level[k] - fixed.level[k]),
  }))
  const normals = decompose({ cells, fit, background: data.background, reporting, rolling, rule, x, i })
  const level = total(levels.map((v) => v.change))
  const historical = normals[0].change + normals[1].change
  const update = normals[2].change + normals[3].change
  const local = level + historical + update
  assert.equal(old.clipped, false)
  close(old.level, level)
  close(old.historical, historical)
  close(old.rolling, update)
  const selected = mask(adaptive).reduce((v, a) => v + a, 0)
  const stages = {}
  for (const [name, p] of Object.entries({ jointOff, refitted, off, staticUpdate, adaptive })) {
    const cut = mask(p).reduce((v, a, j) => (a ? Math.min(v, p[j]) : v), 1)
    const rank = position(p, i)
    stages[name] = { rank, p: p[i], cut, logMargin: Math.log(p[i] / cut) }
    if (name !== 'jointOff') assert.equal(rank, name === 'adaptive' ? old.rank : old.ranks[name])
  }
  const localRank = position(refitted, i, refitted[i] * Math.exp(local))
  const peersRank = position(adaptive, i, adaptive[i] * Math.exp(-local))
  assert.equal(localRank, old.localRank)
  assert.equal(peersRank, old.peersRank)
  const logRatio = Math.log(adaptive[i] / refitted[i])
  const logCut = Math.log(stages.adaptive.cut / stages.refitted.cut)
  close(old.logRatio, logRatio)
  close(old.logCut, logCut)
  return {
    hashes: Object.fromEntries(
      ['scripts/az-trace.mjs', source, 'public/data/clean-lock.json'].map((p) => [p, hash(p)]),
    ),
    issue: iso(time),
    rollingStart: iso(since - 365 * day),
    rollingEndExclusive: iso(since),
    event: { ...event, time: iso(event.time) },
    cell: {
      i,
      lat: cells.lat[i],
      lon: cells.lon[i],
      historicalLargeMonths: counts[i],
      historicalSmallMonths: counts[i + cells.n],
    },
    activity: activity({ cells, i, time, reports, data, f }),
    selected,
    stages,
    vsRefitted: {
      level,
      historical,
      rolling: update,
      local,
      normalization: logRatio - local,
      logRatio,
      logCut,
      localRank,
      peersRank,
    },
    levels,
    normals,
  }
}

if (import.meta.main) {
  const result = trace()
  const text = JSON.stringify(result, null, 2) + '\n'
  if (process.argv[2] === '--check') assert.equal(readFileSync(file, 'utf8'), text)
  else writeFileSync(file, text, { flag: 'wx' })
  console.log(result.stages, result.vsRefitted)
}
