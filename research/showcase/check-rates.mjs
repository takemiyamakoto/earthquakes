// Independent check of the selected Makoto fit and its two matched controls.
// Use completed Rust scores only. No search, model changes or test-time tuning.
import assert from "node:assert/strict"
import { readFileSync, existsSync, writeFileSync } from "node:fs"
import { join } from "node:path"

const results = join(import.meta.dirname, "results")
const cache = join(import.meta.dirname, "../../.cache/showcase/v1")
const json = (dir, name) => JSON.parse(readFileSync(join(dir, name + ".json"), "utf8"))
const chosen = json(results, "choice").chosen
const suffix = chosen === "history" ? "-history" : ""
const names = [chosen, "ridge" + suffix, "boost" + suffix]
const periods = [
  ["warmup", 2000, 2002],
  ["dev", 2004, 2012],
  ["replay", 2014, 2024],
  ["extension", 2026, 2026],
]
const clip = (x, m) => Math.max(-m, Math.min(x, m))
const f32 = Math.fround
const near = (x, y, tol = 1e-8) => assert(Math.abs(x - y) < tol, "Disagreement " + x + " vs " + y)
const loss = (rate, happened, q) => (-Math.expm1(-q * rate) - happened) ** 2

function full(f, z, s) {
  let effect = f.beta[0] * s
  if (f.trees.length) {
    for (const { root, leaves } of f.trees) {
      const branch = leaves[Number(z[root.k] > f32(root.cut))] ?? root
      effect += s * (z[branch.k] > f32(branch.cut) ? branch.right : branch.left)
    }
  } else if (f.rules.length) {
    for (let i = 0; i < f.rules.length; i++) {
      const r = f.rules[i]
      let a = r.rectified ? r.bias / 512 : 0
      for (let k = 0; k < r.weights.length; k++) a += r.weights[k] * z[k]
      if (r.rectified) a = Math.max(a, 0)
      effect += f.beta[i + 1] * f32(s * f32(a / r.norm))
    }
  } else {
    for (let j = 0; j < z.length; j++) effect += f.beta[j + 1] * f32(s * z[j])
  }
  return clip(effect, 0.8)
}

function verify(h) {
  const records = []
  let q = 1,
    priorCells = 0,
    priorEvents = 0,
    priorDue = 0
  const history = [],
    lastChoice = [1, 1, 1]
  const mass = new Float64Array(16),
    mass2 = new Float64Array(16)
  for (const [phase, start, last] of periods) {
    const scores = json(results, "scores-" + phase + "-" + h)
    const days = json(results, "issues-" + phase + "-" + h)
    assert.equal(scores.candidate, chosen)
    const total = names.map(() => ({ log: 0, due: 0, brier: 0 }))
    let index = 0,
      eligible = 0,
      events = 0,
      largestIssueDifference = 0
    for (let year = start; year <= last; year += 2) {
      const ledger = json(cache, `ledger-${h}-${year}`)
      const buf = readFileSync(join(cache, `cells-${h}-${year}-0.bin`))
      const fits = year >= 2002 ? names.map((n) => json(results, `rules/${h}/${year}/${n}`)) : []
      for (const [j, f] of fits.entries()) {
        assert.equal(f.name, names[j])
        assert.equal(f.strength, lastChoice[j])
        assert.equal(f.training_cells, priorCells)
        assert.equal(f.training_events, priorEvents)
        near(f.training_due, priorDue)
        assert.deepEqual(f.indices, fits[0].indices)
        for (const [k, x] of f.indices.entries()) {
          const avg = mass[x] / priorDue
          near(avg, f.center[k], 1e-10)
          near(Math.sqrt(Math.max(1e-15, mass2[x] / priorDue - avg * avg)), f.sd[k], 1e-10)
        }
      }
      const z = new Float32Array(fits[0]?.indices.length ?? 0)
      const test = [0, 0, 0]
      let offset = 0,
        occupied = 0,
        observed = 0
      for (const d of ledger) {
        const issue = days[index++]
        assert.equal(issue[0], d.t)
        assert.equal(issue[1], d.n)
        assert.equal(d.ends, d.t + h)
        while (history.length && history[0].ends <= d.t - 365) history.shift()
        let seen = 300,
          expected = [300, 300]
        for (const prev of history) {
          assert(prev.ends <= d.t)
          seen += prev.n
          expected[0] += prev.due[0]
          expected[1] += prev.due[1]
        }
        for (let j = 0; j < 2; j++) near(d.level[j], seen / expected[j], 1e-11)
        history.push(d)
        observed += d.n
        occupied += d.occupied
        let dayGain = 0
        for (let n = 0; n < d.modeled; n++, offset += 100) {
          assert.equal(buf.readUInt16LE(offset), d.t)
          const count = buf.readUInt16LE(offset + 6),
            mu = buf.readDoubleLE(offset + 8)
          const s = buf.readFloatLE(offset + 96)
          assert(mu > 0 && s > 0 && s <= 1)
          priorCells++
          priorEvents += count
          priorDue += mu
          eligible++
          events += count
          for (let k = 0; k < 16; k++) {
            const v = buf.readFloatLE(offset + 16 + 4 * k)
            mass[k] += mu * v
            mass2[k] += mu * v * v
          }
          if (!fits.length) continue
          const form = fits[0]
          for (let k = 0; k < z.length; k++) {
            const raw = buf.readFloatLE(offset + 16 + 4 * form.indices[k])
            z[k] = clip((raw - form.center[k]) / form.sd[k], 4)
          }
          const original = loss(mu, Number(count > 0), q)
          for (let j = 0; j < fits.length; j++) {
            const v = full(fits[j], z, s)
            test[j] += (count * v) / 2 - mu * (Math.exp(v) - Math.exp(v / 2))
            // The 2002 model is only used for the first strength decision.
            if (year < 2004) continue
            const adjustment = v * fits[j].strength
            const changed = mu * Math.exp(adjustment)
            const gain = count * adjustment + mu - changed
            total[j].log += gain
            total[j].due += changed - mu
            total[j].brier += loss(changed, Number(count > 0), q) - original
            if (!j) dayGain += gain
          }
        }
        near(dayGain, issue[2], 1e-7)
        largestIssueDifference = Math.max(largestIssueDifference, Math.abs(dayGain - issue[2]))
      }
      assert.equal(offset, buf.length)
      q = (100 + occupied) / (100 + observed)
      if (year >= 2002) for (let j = 0; j < 3; j++) lastChoice[j] = test[j] > 0 ? 1 : 0.5
    }
    assert.equal(index, days.length)
    assert.equal(eligible, scores.supportCells)
    assert.equal(events, scores.supportEvents)
    const ref = scores.models.Soon
    for (const [k, name] of names.entries()) {
      const trial = scores.trials[name]
      near(total[k].log, trial.score - ref.score, 1e-6)
      near(total[k].due, trial.expected - ref.counts.expected, 1e-6)
      near(total[k].brier, (trial.brier - ref.brier) * ref.counts.cells, 1e-6)
    }
    records.push({ days: h, phase, issues: index, eligible, events, largestIssueDifference })
    console.log("Checked", h, phase, eligible)
  }
  return records
}

const checks = [1, 7, 30].flatMap(verify)
const path = join(results, "independent.json")
const report = JSON.stringify({ names, checks }, null, 2) + "\n"
if (existsSync(path)) assert.equal(readFileSync(path, "utf8"), report)
else writeFileSync(path, report, { flag: "wx" })
