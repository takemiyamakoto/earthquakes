"use strict"
const $ = (id) => document.getElementById(id)
const number = (x) => x.toLocaleString("en-US")
const date = (day) =>
  new Date(day * 86400000).toLocaleDateString("en-GB", {
    month: "short",
    day: "2-digit",
    year: "numeric",
    timeZone: "UTC",
  })
const fixed = (x, n = 4) => x.toFixed(n).replace("-", "−")
const signed = (x, n = 4) => (x > 0 ? "+" : "") + fixed(x, n)
const fraction = (p, n = 2) => fixed(p * 100, n) + "%"
const chance = (p) =>
  p === 0 ? "0%" : p < 1e-3 ? +(p * 100).toPrecision(3) + "%" : fraction(p, p < 0.01 ? 3 : 2)
const mu = (x) => (+x.toPrecision(5)).toString()
const range = (v) => signed(v[0]) + " to " + signed(v[1])
const short = (x) =>
  x === "candidate"
    ? "New fit"
    : x === "flat"
      ? "Linear Outlook"
      : x === "delayed"
        ? "Delayed inputs"
        : x === "steady"
          ? "Steady"
          : x
const versus = (a, b) => short(a) + " vs " + short(b)
const labels = {
  Gain: "Largest gain",
  Middle: "Median day",
  Loss: "Largest loss",
  July: "July sample",
}
const all = (sel) => [...document.querySelectorAll(sel)]
const press = (key, v) =>
  all("[data-" + key + "]").forEach((b) =>
    b.setAttribute("aria-pressed", b.dataset[key] === String(v)),
  )
const table = (id, cols, rows, highlight) => {
  const cells = (tag, values) => values.map((v) => "<" + tag + ">" + v + "</" + tag + ">").join("")
  $(id).innerHTML =
    "<thead><tr>" +
    cells("th", cols) +
    "</tr></thead><tbody>" +
    rows
      .map(
        (r) =>
          '<tr class="' + (r[0] === highlight ? "selected" : "") + '">' + cells("td", r) + "</tr>",
      )
      .join("") +
    "</tbody>"
}
const list = (pairs) => pairs.map(([key, v]) => "<dt>" + key + "</dt><dd>" + v + "</dd>").join("")
const color = (x) => (x < 0 ? "var(--warm)" : "var(--aqua)")
function bars(id, items) {
  const s = 49 / Math.max(1e-9, ...items.flatMap((d) => d.slice(1).map(Math.abs)))
  $(id).innerHTML = items
    .map(([key, v, lo, hi]) => {
      const left = lo === undefined ? Math.min(v, 0) : lo
      const w = lo === undefined ? Math.abs(v) : hi - lo
      const line = "left:" + (50 + left * s) + "%;width:" + w * s + "%;background:" + color(v)
      const mark =
        lo === undefined
          ? '<b style="' + line + '"></b>'
          : '<i style="' +
            line +
            '"></i><b class="point" style="left:' +
            (50 + v * s) +
            "%;background:" +
            color(v) +
            '"></b>'
      const title = lo === undefined ? signed(v, 6) : range([lo, hi])
      return (
        '<div class="graphRow" title="' +
        title +
        '"><span>' +
        key +
        '</span><div class="track">' +
        mark +
        '</div><span class="num">' +
        signed(v, v && Math.abs(v) < 0.0001 ? 5 : 4) +
        "</span></div>"
      )
    })
    .join("")
}
const verdict = ATLAS.verdict
let model = verdict.makotoWin ? "candidate" : "Outlook",
  base,
  dayIndex,
  horizon = 1
const sample = () => ATLAS.samples[model]
const render = linkedMaps(inspect)
function explain(frame, row, model) {
  const fit = ATLAS.rules[frame.fit][model],
    names = ATLAS.names[model]
  const x = row[7],
    isNew = model === "candidate",
    indices = isNew ? fit.indices : fit.columns
  const centers = isNew ? fit.center : fit.mean,
    sd = isNew ? fit.sd : fit.deviation
  const clip = (z) => Math.max(-4, Math.min(4, z))
  const z = indices.map((k, j) => clip((x[k] - centers[j]) / sd[j]))
  const dot = (w) => w.reduce((t, a, j) => t + a * z[j], 0)
  const support = row[6],
    strength = isNew ? fit.strength : 1
  const intercept = (isNew ? fit.beta[0] : fit.bias) * support
  let flat = isNew ? 0 : dot(fit.tilt),
    bent = 0
  const proposals = (isNew ? fit.rules : fit.creases).map((r, i) => {
    const weights = z.map(() => 0)
    if (isNew) r.weights.forEach((v, k) => (weights[k] = v / r.norm))
    else r.axes.forEach(([k, v]) => (weights[k] = v))
    const hinge = !isNew || r.rectified
    const bias = isNew ? (hinge ? r.bias / (512 * r.norm) : 0) : r.bias
    const beta = isNew ? fit.beta[i + 1] : r.weight
    const activation = dot(weights) + bias
    const effect = beta * (hinge ? Math.max(0, activation) : activation) * support
    if (hinge) bent += effect
    else flat += effect
    return { i, weights, hinge, beta, bias, activation, effect }
  })
  const v = intercept + flat + bent,
    limit = isNew ? 0.8 : 3
  const actual = Math.log(row[5] / row[4])
  const bounded = Math.max(-limit, Math.min(limit, v)) * strength
  if (Math.abs(bounded - actual) > 0.00001)
    throw new Error("local explanation mismatch at " + row[0])
  return {
    fit,
    names,
    x,
    indices,
    z,
    support,
    strength,
    intercept,
    v,
    flat,
    bent,
    actual,
    proposals,
    isNew,
  }
}
function terms(frame, row) {
  const {
    fit,
    names,
    x,
    indices,
    z,
    support,
    strength,
    intercept,
    v,
    flat,
    bent,
    actual,
    proposals,
    isNew,
  } = explain(frame, row, model)
  const show = [
    ["Intercept", intercept],
    ["Linear directions", flat],
    ["Makoto hinges", bent],
  ]
  if (Math.abs(actual - v) > 1e-6) show.push(["Cap and shrinkage", actual - v])
  bars("parts", show)
  proposals.sort((a, b) => Math.abs(b.effect) - Math.abs(a.effect))
  $("rule").hidden = proposals.length === 0
  if (!proposals.length) return
  const select = $("ruleNumber")
  select.replaceChildren(
    ...proposals.map((rule) => {
      const text =
        "Rule " +
        (rule.i + 1) +
        " · " +
        (rule.hinge ? "rectified" : "linear") +
        " · " +
        signed(rule.effect, 5)
      return new Option(text, rule.i)
    }),
  )
  const display = () => {
    const lead = proposals[select.selectedIndex]
    $("rule").querySelector("summary").textContent = "Inspect the rules fitted before " + frame.fit
    const raw = isNew ? fit.rules[lead.i] : null
    $("proposal").textContent = raw
      ? "Makoto draw " +
        raw.draw +
        ". Integer weights [" +
        raw.weights.join(", ") +
        "], bias " +
        raw.bias +
        ", divisor " +
        raw.divisor +
        ". The fitted model normalizes the direction and replaces the proposed output weight."
      : "Outlook retained this direction and threshold in standardized units. The coefficient was refitted on the historical exposure."
    const expression = lead.hinge ? "max(0, w·z " + signed(lead.bias) + ")" : "w·z"
    $("formula").textContent =
      fixed(lead.beta) +
      " × " +
      expression +
      " × " +
      fixed(support, 3) +
      " = " +
      signed(lead.effect, 5) +
      " log units before the cap. " +
      "The direction acts on standardized inputs z clipped to ±4. The likelihood fit estimates the coefficient. " +
      (isNew ? "The final strength is " + strength + "." : "")
    table(
      "direction",
      ["Input", "Raw", "z", "Weight", "Weight × z"],
      indices
        .map((k, j) => [
          names[k],
          mu(x[k]),
          fixed(z[j], 3),
          fixed(lead.weights[j], 3),
          signed(lead.weights[j] * z[j], 3),
        ])
        .filter((r, j) => lead.weights[j] !== 0),
    )
  }
  select.onchange = display
  display()
}
function inspect(frame, row) {
  const [i, lat, lon, y, before, after, support, features, linear] = row
  const p = (m) => -Math.expm1(-frame.q * m)
  const visible = $("show").checked
  const log = Math.log(after / before)
  $("cell").textContent = "· " + number(i)
  $("coords").textContent =
    fixed(Math.abs(lat), 2) +
    "° " +
    (lat >= 0 ? "N" : "S") +
    "   " +
    fixed(Math.abs(lon), 2) +
    "° " +
    (lon >= 0 ? "E" : "W")
  $("oldChance").textContent = chance(p(before))
  $("newChance").textContent = chance(p(after))
  $("here").textContent = visible ? "Selected cell · " + y + " recorded" : ""
  $("outcome").textContent = visible
    ? y === 0
      ? "No M5+ recorded in this cell."
      : y + " M5+ " + (y === 1 ? "event" : "events") + " recorded in this cell."
    : "Recorded events hidden."
  const lines = [
    [short(base) + " expected count", mu(before)],
    [short(model) + " expected count", mu(after)],
    ["Count multiplier", fixed(after / before, 4) + "×"],
  ]
  if (visible) lines.push(["Local score change", signed(y * log - after + before, 6) + " nats"])
  $("numbers").innerHTML = list(lines)
  $("readout").textContent = visible
    ? number(frame.events) +
      " M5+ worldwide on this day. Every cell contributes an expected-count penalty, even when it stays empty."
    : "The example dates were selected using outcomes."
  $("rule").hidden = !features
  $("parts").innerHTML = ""
  if (!features) {
    $("why").textContent =
      "The new fit abstains here. No M4+ report lay within 100 km of the center in the preceding seven days. Soon carries through unchanged."
    return
  }
  $("why").textContent =
    model === "candidate"
      ? "Recent activity opened the correction. Its local support weight is " +
        fixed(support, 3) +
        ". These terms add to the change in log expected count."
      : "Outlook tilts the ETAS rate, then adds bends found by Makoto Learn. The linear fit trained without bends gives " +
        chance(p(linear)) +
        " here. Contributions below are in log expected count."
  terms(frame, row)
}
function gotoDay(i) {
  dayIndex = i
  const days = sample(),
    f = days[i]
  press("pick", f.kind)
  $("date").textContent = date(f.day)
  $("stamp").textContent = date(f.day)
  $("slider").max = days.length - 1
  $("slider").value = i
  $("slider").style.setProperty("--fill", (100 * i) / (days.length - 1) + "%")
  $("slider").setAttribute("aria-valuetext", date(f.day) + ", " + labels[f.kind])
  $("prev").disabled = i === 0
  $("next").disabled = i === days.length - 1
  $("first").textContent = days[0].year
  $("last").textContent = days.at(-1).year
  $("samples").textContent = labels[f.kind] + " · " + (i + 1) + " / " + days.length
  $("dayScore").textContent = signed(f.delta, 3)
  $("dayScore").className = "mono " + (f.delta >= 0 ? "positive" : "negative")
  render(f)
}
function compare(name) {
  const kind = sample()?.[dayIndex]?.kind ?? "Gain"
  const t = sample()?.[dayIndex]?.day
  model = name
  base = model === "candidate" ? "Soon" : "ETAS"
  press("model", model)
  $("baseName").textContent = base
  $("newName").textContent = short(model)
  const s = ATLAS.scores[1]
  const v = s.pairs[model + " over " + base]
  $("headline").textContent =
    short(model) +
    (v.gain > 0 ? " gained " : " lost ") +
    fixed(Math.abs(v.gain)) +
    " nats per M5+ event against " +
    base +
    " across " +
    number(s.models[base].counts.events) +
    " earthquakes (95% range " +
    range(v.interval) +
    ")" +
    (model === "Outlook"
      ? ". Gain over linear Outlook was " + signed(s.pairs["Outlook over flat"].gain) + "."
      : ". The daily target was +0.0050.")
  gotoDay(sample().findIndex((d) => (kind === "July" ? d.day === t : d.kind === kind)))
  results()
}
for (const b of all("[data-model]")) b.onclick = () => compare(b.dataset.model)
for (const b of all("[data-pick]"))
  b.onclick = () => gotoDay(sample().findIndex((d) => d.kind === b.dataset.pick))
for (const b of all("[data-days]"))
  b.onclick = () => {
    horizon = Number(b.dataset.days)
    results()
  }
$("slider").oninput = (e) => gotoDay(+e.target.value)
$("prev").onclick = () => gotoDay(dayIndex - 1)
$("next").onclick = () => gotoDay(dayIndex + 1)

function calibration(s) {
  const grid = [1e-6, 1e-5, 0.0001, 0.001, 0.01, 0.1, 1],
    rows = []
  const u = (x) => 65 + Math.max(0, Math.log10(x) + 6) * 52,
    v = (y) => 339 - (u(y) - 65)
  const line = (a, b, c, d, color) =>
    '<path d="M' + a + " " + b + "L" + c + " " + d + '" stroke="' + color + '"/>'
  const label = (x, y, str, anchor) =>
    '<text x="' +
    x +
    '" y="' +
    y +
    '" text-anchor="' +
    anchor +
    '" fill="#a7bdc8" font-size="11">' +
    str +
    "</text>"
  let svg =
    '<svg viewBox="0 0 400 400" role="img" aria-label="Calibration on logarithmic axes. See the probability bands table for all frequencies.">'
  for (const x of grid) {
    svg += line(u(x), 27, u(x), 339, "#2b4150") + line(65, v(x), 377, v(x), "#2b4150")
    const tag = +(x * 100).toPrecision(3) + "%"
    svg += label(u(x), 359, tag, "middle") + label(56, v(x) + 4, tag, "end")
  }
  svg +=
    line(65, 339, 377, 27, "#b9c6cc") +
    label(221, 390, "Stated chance →", "middle") +
    label(65, 14, "Recorded frequency ↑", "start")
  for (const name of [base, model]) {
    const summary = s.models[name]
    summary.bands.forEach((b, i) => {
      if (!b.cells) return
      const x = b.expected / b.cells,
        y = b.occupied / b.cells
      rows.push([
        short(name),
        chance(s.edges[i]) + " – " + chance(s.edges[i + 1]),
        number(b.cells),
        number(b.occupied),
        chance(x),
        chance(y),
      ])
      if (x < 1e-6 || y < 1e-6) return
      const title =
        "<title>" + short(name) + " · stated " + chance(x) + " · observed " + chance(y) + "</title>"
      svg +=
        name === base
          ? '<rect x="' +
            (u(x) - 5) +
            '" y="' +
            (v(y) - 5) +
            '" width="10" height="10" fill="#85cbea">' +
            title +
            "</rect>"
          : '<circle cx="' +
            u(x) +
            '" cy="' +
            v(y) +
            '" r="4" stroke="#08131d" stroke-width="1" fill="#ffbc81">' +
            title +
            "</circle>"
    })
  }
  $("calPlot").innerHTML = svg + "</svg>"
  $("calKey").innerHTML = "<span>" + short(base) + "</span><span>" + short(model) + "</span>"
  table("bands", ["Forecast", "Band", "Cells", "Occupied", "Stated", "Recorded"], rows)
  const m = s.models[model],
    n = s.models[base]
  $("reliability").innerHTML =
    "<h3>" +
    versus(model, base) +
    " · " +
    horizon +
    " day" +
    (horizon > 1 ? "s" : "") +
    "</h3><dl>" +
    list([
      ["Cell-issues", number(m.counts.cells)],
      ["Occupied cells", number(m.counts.events - m.counts.repeats)],
      [short(base) + " Brier score", mu(n.brier)],
      [short(model) + " Brier score", mu(m.brier)],
      [short(model) + " under Poisson", mu(m.brierPoisson)],
      ["Change in Brier score", signed(100 * (m.brier / n.brier - 1), 3) + "%"],
      ["Calibration error per occupancy", fixed(m.calibration)],
    ]) +
    "</dl>"
  $("bandTitle").textContent = horizon + "-day occurrence probability"
  const high = m.bands.at(-1)
  $("highBand").textContent = high.cells
    ? "For the " +
      number(high.cells) +
      " cell-issues at or above 50%, " +
      short(model) +
      " averaged " +
      chance(high.expected / high.cells) +
      ". The recorded frequency was " +
      chance(high.occupied / high.cells) +
      "."
    : "No forecasts reached the 50% band."
  $("conversion").textContent =
    "Lower Brier is better. We convert a count μ to 1 − exp(−qμ), using the previous block’s fraction of first arrivals shrunk toward one. Plain Poisson sets q to one. The plot omits bands below 0.0001% on either axis. The table includes every nonempty band."
}
function results() {
  press("days", horizon)
  const s = ATLAS.scores[horizon]
  const keys = [
    [model, base],
    ["Outlook", "ETAS"],
    ["Outlook", "flat"],
    ["Soon", "Next"],
    ["candidate", "Soon"],
    ["delayed", "Soon"],
  ]
  const seen = new Set(),
    groups = []
  for (const [a, b] of keys) {
    const key = a + " over " + b,
      pair = s.pairs[key]
    if (seen.has(key) || !pair) continue
    seen.add(key)
    groups.push([versus(a, b), pair.gain, ...pair.interval])
  }
  bars("gains", groups)
  const p = s.pairs[model + " over " + base]
  const folds = s.pairs["Outlook over flat"]
  const matched = s.trials[verdict.candidate === "history" ? "ridge-history" : "ridge"]
  $("attribution").textContent =
    (folds
      ? "Outlook’s bends improved on its linear control by " +
        signed(folds.gain, 5) +
        " nats per event (" +
        range(folds.interval) +
        "). Both used the same inputs with slightly different historical standardization windows. "
      : "The separate linear Outlook comparison is available only at 24 hours. ") +
    "Soon beat Outlook by " +
    signed(s.pairs["Soon over Outlook"].gain, 5) +
    ". The new fit scored " +
    signed(matched.candidateOver, 5) +
    " nats per event relative to ridge regression on the same inputs."
  $("decision").textContent = verdict.makotoWin
    ? "The new fit passed the exploratory criteria, including the matched learner comparisons."
    : (verdict.passed
        ? "The new fit passed the forecast rule. Its advantage over the matched controls remains unresolved."
        : "The new fit missed " +
          Object.values(verdict.checks).filter((x) => !x).length +
          " of " +
          Object.keys(verdict.checks).length +
          " requirements for a forecasting improvement.") + " The live forecast is unchanged."
  $("uncertainty").textContent =
    "Lines span 95% of 2,000 paired resamples of geographic blocks by quarter. For " +
    versus(model, base) +
    " the range is " +
    range(p.interval) +
    ". Wider blocks or different dependence can change this range."
  const years = Object.entries(s.years).map(([k, a]) => [
    k,
    (a[model].score - a[base].score) / a.events,
  ])
  const scale = 49 / Math.max(...years.map((r) => Math.abs(r[1])), 1e-8)
  $("years").innerHTML = years
    .map(
      ([y, x]) =>
        '<div title="' +
        y +
        " · " +
        signed(x) +
        ' nats per event"><i style="background:' +
        color(x) +
        ";height:" +
        Math.abs(x) * scale +
        "%;" +
        (x < 0 ? "top" : "bottom") +
        ':50%"></i><span>' +
        y.slice(-2) +
        "</span></div>",
    )
    .join("")
  $("yearHeading").textContent =
    versus(model, base) + " · " + years.filter((d) => d[1] > 0).length + " of 12 years positive"
  $("omission").textContent =
    "Omitting the busiest regional quarter (" +
    number(s.largestBlock.events) +
    " events) leaves " +
    signed(p.withoutLargest) +
    " nats per event. These are " +
    horizon +
    "-day issues."
  const m = s.models[model].counts
  const original = s.models[base].counts
  const groupsToShow = [
    ["Quiet", s.groups.quiet],
    ["Active", s.groups.active],
    ["Deep slab footprint", s.groups.deep],
    ...["180° W to 90° W", "90° W to 0°", "0° to 90° E", "90° E to 180° E"].map((label, i) => [
      label,
      s.longitudeQuadrants[i],
    ]),
  ]
  const pairs = [["Outlook", "ETAS"]]
  if (folds) pairs.push(["Outlook", "flat"])
  pairs.push(["candidate", "Soon"])
  table(
    "subgroups",
    ["Subset", "Events", ...pairs.map(([x, y]) => versus(x, y))],
    groupsToShow.map(([label, g]) => [
      label,
      number(g.events),
      ...pairs.map(([x, y]) => signed((g[x].score - g[y].score) / g.events, 5)),
    ]),
  )
  $("components").textContent =
    "The table gives nats per event. Worldwide, " +
    versus(model, base) +
    " changed the event log term by " +
    signed(m.first_log - original.first_log, 2) +
    " nats for " +
    number(m.events - m.repeats) +
    " first arrivals in occupied cell-issues and " +
    signed(m.repeat_log - original.repeat_log, 2) +
    " nats for " +
    number(m.repeats) +
    " repeats. The expected-count penalty contributed " +
    signed(original.expected - m.expected, 2) +
    " nats across all cells."
  const order = [
    "steady",
    "ETAS",
    "flat",
    "Outlook",
    "Next",
    "Soon",
    "candidate",
    "delayed",
  ].filter((k) => s.models[k])
  table(
    "comparison",
    ["Method", "Events", "Expected", "Log score", "Brier", "Top 5% hits", "Misses"],
    order.map((k) => {
      const t = s.models[k]
      return [
        short(k),
        number(m.events),
        number(Math.round(t.counts.expected)),
        fixed(t.score, 1),
        mu(t.brier),
        fraction(t.hitRate),
        number(t.miss),
      ]
    }),
    short(model),
  )
  table(
    "controls",
    ["Fit", "Gain vs Soon", "95% range", "New fit minus this fit", "95% range"],
    Object.entries(s.trials).map(([k, v]) => [
      k,
      signed(v.gain),
      range(v.interval),
      signed(v.candidateOver),
      range(v.candidateOverRange),
    ]),
    verdict.candidate,
  )
  const reps = verdict.seeds.replay[horizon]
  $("seed").textContent =
    "The locked " +
    verdict.candidate +
    " design used seed 731. Its gains with seeds 731, 1731 and 2731 were " +
    reps.gains.map((v) => signed(v)).join(", ") +
    " nats per event. Delayed inputs perturb the extra features while keeping the original Soon counts fixed."
  calibration(s)
}
$("limits").textContent =
  "The " +
  verdict.candidate +
  " design was selected on daily performance in 2004–2013. Later years were already familiar. The separate exploratory 2026 replay through 21 December gave " +
  signed(verdict.extension[1].gain) +
  " nats per event over Soon in 24 hours. Boosted trees gained more on the same inputs. Small events can be missed, the ocean response remains uncertain, and the tidal interaction lost on other slab systems. A fresh prospective test would need separate approval."
$("costs").textContent = ATLAS.costs
compare(model)
