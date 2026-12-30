const $ = (id) => document.getElementById(id);
const count = (x) => x.toLocaleString("en-US");
const num = (x, d = 6) =>
  (x < 0 ? "−" : x > 0 ? "+" : "") + Math.abs(x).toFixed(d);
const percent = (x) => (100 * x).toFixed(1) + "%";
const interval = (pair) => pair.map((x) => num(x, 5)).join(" to ");
const dateLabel = (s) =>
  new Date(s + "T00:00Z").toLocaleDateString("en-US", {
    month: "short",
    day: "numeric",
    timeZone: "UTC",
  });
const which = { earlier: "ordinary", horizon: "1", scenario: "delayed" };
const names = {
  replay: "2014–25 · Main replay",
  extension: "2026 · Through Dec 21",
  dev: "2004–13 · Development",
};
const cell = evidence.traces.cart;
const labels = {
  ridge: "Matched ridge",
  cart: "Matched CART",
  oldRidge: "Prior ridge",
  oldCart: "Prior CART",
  oldDeep: "Prior Deep",
  Soon: "Soon",
  relu: "ReLU",
  geometry: "Geometry",
  deep: "Deep",
  mixed: "Makoto mix",
  original: "Mix · original",
  selected: "Mix · calibrated",
};
const getRows = (values, cls = "") =>
  '<tr class="' +
  cls +
  '">' +
  values.map((d) => "<td>" + d + "</td>").join("") +
  "</tr>";
const sum = (a, k) => a.reduce((v, item) => v + item[k], 0);
const yr = 28;
let active = yr;
function choose(id, draw) {
  const buttons = Array.from($(id).children);
  function apply() {
    buttons.forEach((b) =>
      b.setAttribute("aria-pressed", b.dataset.value === which[id]),
    );
  }
  buttons.forEach(
    (b) =>
      (b.onclick = () => {
        which[id] = b.dataset.value;
        apply();
        draw();
      }),
  );
  apply();
}
function weekly() {
  const raw = evidence.daily[which.earlier];
  const omit = $("omit").checked;
  const issues = raw.days.map((d) =>
    d.date === cell.date && omit
      ? {
          ...d,
          gain: d.gain - cell.contribution,
          events: d.events - cell.events,
        }
      : d,
  );
  const weeks = [];
  for (let j = 0; j < issues.length; j += 7) {
    const days = issues.slice(j, j + 7);
    weeks.push({ days, gain: sum(days, "gain"), events: sum(days, "events") });
  }
  const wins = weeks.filter((a) => a.gain > 0).length;
  const total = sum(weeks, "gain"),
    n = sum(weeks, "events");
  $("leader").textContent =
    (total > 0 ? "CART" : "Deep") +
    " ahead by " +
    Math.abs(total).toFixed(3) +
    " nats";
  $("edge").textContent =
    num(total / n) + " per event · " + count(n) + " events";
  const bound = Math.max(...weeks.map((d) => Math.abs(d.gain)));
  function show(i) {
    active = i;
    const w = weeks[i],
      a = w.days;
    $("week").textContent =
      dateLabel(a[0].date) + " – " + dateLabel(a.at(-1).date);
    $("weekTotal").textContent =
      count(w.events) +
      " events · " +
      num(w.gain, 4) +
      " nats for CART vs Deep";
    $("days").innerHTML = a
      .map(
        (d) =>
          '<span class="' +
          (d.gain < 0 ? "down" : "") +
          '"><small>' +
          dateLabel(d.date) +
          "</small>" +
          num(d.gain, 3) +
          "</span>",
      )
      .join("");
    Array.from($("bars").children).forEach((b, j) => {
      b.setAttribute("aria-pressed", j === i);
      b.tabIndex = j === i ? 0 : -1;
    });
  }
  if (!$("bars").children.length) {
    $("bars").innerHTML = weeks
      .map(() => '<button class="bar"><i></i></button>')
      .join("");
  }
  Array.from($("bars").children).forEach((b, i) => {
    const w = weeks[i],
      h = (45 * Math.abs(w.gain)) / bound;
    const name =
      "Week starting " +
      dateLabel(w.days[0].date) +
      ", " +
      num(w.gain, 4) +
      " nats for CART vs Deep";
    b.setAttribute("aria-label", name);
    b.title = name;
    const bar = b.firstElementChild;
    bar.style.top = 50 - (w.gain > 0 ? h : 0) + "%";
    bar.style.height = h + "%";
    bar.className = w.gain < 0 ? "purple" : "";
    b.onclick = () => show(i);
    b.onpointermove = (e) => {
      if (e.pointerType === "mouse" && i !== active) show(i);
    };
    b.onkeydown = (e) => {
      const j = {
        ArrowRight: i + 1,
        ArrowLeft: i - 1,
        Home: 0,
        End: weeks.length - 1,
      }[e.key];
      if (j === undefined) return;
      e.preventDefault();
      if (j >= 0 && j < weeks.length) {
        show(j);
        $("bars").children[j].focus({ preventScroll: true });
      }
    };
  });
  show(active);
  $("july").onclick = () => show(yr);
  $("interpretation").textContent =
    "CART won " +
    wins +
    " of " +
    weeks.length +
    " weeks. " +
    (omit
      ? "This removes only the ten events and expected-count terms in one cell on July 17. The models were held fixed."
      : "The July 17 cell contributed " +
        num(cell.contribution, 3) +
        " nats. Resampling whole weeks gives a 95% range of " +
        interval(raw.weeklyRange) +
        " nats per event for CART minus Deep. The comparison is uncertain.");
}
$("story").textContent =
  "On July 17, the previous models each expected fewer than 0.003 M5+ events in this cell. Ten occurred, including an M7.3. A small change in log rate counted ten times.";
$("trace").innerHTML = getRows([
  "July 17",
  ...[cell.soon, cell.ridge, cell.cart.expected, cell.deep.expected].map((x) =>
    x.toFixed(6),
  ),
]);
$("chain").textContent =
  "The last local report was about 48 hours old. One tree split on the alignment of nearby events, then on how tightly their activity clustered. Both trees raised the rate. Short distance and high local persistence shut off the first unit of one Deep chain. Together the two chains lowered the rate.";
choose("earlier", weekly);
$("omit").onchange = weekly;
weekly();

function probability(p) {
  const { period } = document.getElementById("period").dataset;
  const a = p.probabilities.original,
    b = p.probabilities.selected;
  const [n, t, y] = a.originalHigh;
  const v = b.originalHigh[1];
  $("probabilityTitle").textContent =
    "Hold fixed the " +
    count(n) +
    " cell forecasts where the original conversion gave the mix at least a 50% chance of one or more M5+ events. Compare the same expected counts using a negative binomial model of clustering.";
  $("frequencies").innerHTML = n
    ? [
        ["Original", t / n],
        ["Recalibrated", v / n],
        ["Recorded", y / n],
      ]
        .map(
          ([k, f]) =>
            '<div class="frequency"><span>' +
            k +
            '</span><b><i style="width:' +
            100 * f +
            '%"></i></b><strong>' +
            percent(f) +
            "</strong></div>",
        )
        .join("")
    : "No forecasts in this band.";
  const del = p.changes.original;
  $("frequencyText").textContent =
    "Across all cells, the change in Bernoulli log score was " +
    num(del.log[0]) +
    " nats per occupied cell. The paired 95% quarter range was " +
    interval(del.log.slice(1)) +
    ".";
  $("loss").innerHTML = ["Soon", "original", "selected"]
    .map((k) => {
      const d = p.probabilities[k];
      return getRows(
        [labels[k], d.brier.toFixed(4), d.error.toFixed(4), d.log.toFixed(1)],
        k === "selected" ? "chosen" : "",
      );
    })
    .join("");
  const edges = [
    "0",
    "0.0001",
    "0.001",
    "0.01",
    "0.1",
    "1",
    "5",
    "10",
    "25",
    "50",
    "100",
  ];
  const pretty = (x) =>
    (100 * x >= 0.1 ? (100 * x).toFixed(2) : Number((100 * x).toPrecision(2))) +
    "%";
  $("bands").innerHTML = b.bands
    .map(([m, e, g], i) =>
      getRows([
        edges[i] + "–" + edges[i + 1] + "%",
        count(m),
        m ? pretty(e / m) : "—",
        m ? pretty(g / m) : "—",
      ]),
    )
    .join("");
  const earlier =
    evidence.old[period][which.scenario === "delayed" ? "delayed" : "Deep"];
  const u = earlier.reference.fixedHigh,
    l = earlier.monotone.fixedHigh;
  $("oldCurveTitle").textContent = "Earlier Deep model · 24 hours";
  $("oldCurve").textContent =
    "On its original " +
    count(u.cells) +
    " high forecasts, an independently fitted monotone curve changed the mean chance from " +
    percent(u.forecast) +
    " to " +
    percent(l.forecast) +
    ". Events occurred in " +
    percent(u.observed) +
    " of those cells. Brier loss per million moved from " +
    earlier.reference.brierPerMillion.toFixed(4) +
    " to " +
    earlier.monotone.brierPerMillion.toFixed(4) +
    ".";
}
function compare() {
  const period = $("period").value;
  $("period").dataset.period = period;
  const p = evidence.periods[period][which.scenario][which.horizon];
  $("denominator").textContent =
    count(p.events) + " events · " + count(p.issues) + " issues";
  const g = p.methods;
  const rows = [
    ["Soon", g.selected.gain, g.selected.regionRange],
    ...["ridge", "cart", "oldDeep"].map((k) => [
      k,
      g[k].selectedMinus,
      g[k].pairedRange,
    ]),
  ];
  const bound = Math.max(...rows.flatMap((x) => x[2].map(Math.abs))) * 1.06;
  const scale = (x) => 50 + (50 * x) / bound;
  $("contrasts").innerHTML = rows
    .map(
      ([name, point, r]) =>
        '<div class="comparison ' +
        (point < 0 ? "down" : "") +
        '"><span>' +
        labels[name] +
        '</span><span class="track"><i style="left:' +
        scale(r[0]) +
        "%;width:" +
        (scale(r[1]) - scale(r[0])) +
        '%"></i><i style="left:' +
        scale(point) +
        '%"></i></span><span><b class="bold">' +
        num(point) +
        "</b><small>" +
        interval(r) +
        "</small></span></div>",
    )
    .join("");
  const good = rows
    .slice(0, 3)
    .filter((d) => d[2][0] > 0)
    .map((d) => labels[d[0]]);
  $("test").textContent =
    (good.length
      ? "The paired range favors the mix over " + good.join(", ") + ". "
      : "No paired range shows a clear gain over Soon or either matched control. ") +
    (period === "extension"
      ? "The extension covers only part of one year."
      : period === "dev"
        ? "These years informed selection."
        : "These years had already been used for other experiments.");
  $("designs").innerHTML = [
    "mixed",
    "deep",
    "relu",
    "geometry",
    "ridge",
    "cart",
    "oldRidge",
    "oldCart",
    "oldDeep",
  ]
    .map((k) => {
      const v = p.variants[k];
      return getRows(
        [
          labels[k],
          num((v || g[k]).gain),
          v ? num(v.dynamic) : "—",
          v ? num(v.fixed) : "—",
        ],
        k === "mixed" ? "chosen" : "",
      );
    })
    .join("");
  const x = evidence.transfer[period]?.[which.scenario];
  $("transfer").hidden = !x;
  if (x) {
    $("learned").textContent =
      "Using only earlier forecasts, a separate learner weights the previous Deep correction and the new feature pairs. At 24 hours it scored " +
      num(x.gains.transfer) +
      " nats per event against Soon.";
    $("transferRows").innerHTML = [
      ["Soon", "Soon"],
      ["linear", "Transfer ridge"],
      ["tree", "Transfer CART"],
      ["mixed", "Fixed Makoto mix"],
    ]
      .map(([k, name]) => {
        const r = x.transferMinus[k];
        return getRows([
          name,
          num(r.gain),
          r.geographic ? interval(r.geographic) : "—",
        ]);
      })
      .join("");
  }
  probability(p);
}
$("period").innerHTML = Object.keys(evidence.periods)
  .map((key) => '<option value="' + key + '">' + names[key] + "</option>")
  .join("");
$("period").onchange = compare;
choose("scenario", compare);
choose("horizon", compare);
compare();

const scene = () => evidence.scenes.cases[$("scene").value];
const slider = $("moveDay");
let cellIndex;
function inspectCell(i) {
  const s = scene();
  const [id, lat, lon] = s.cells[i];
  const [n, kind, rule, mu, ridge, tree, mix, original, calibrated] =
    s.frames[Number(slider.value)].rows[i];
  const coord = (v, letters) =>
    Math.abs(v).toFixed(2) + "° " + letters[v < 0 ? 1 : 0];
  cellIndex = i;
  for (const m of ["baseGrid", "mixGrid"]) {
    [...$(m).children].forEach((b, j) => {
      b.setAttribute("aria-pressed", j === i);
      b.tabIndex = j === i ? 0 : -1;
    });
  }
  $("position").textContent =
    coord(lat, "NS") + ", " + coord(lon, "EW") + " · " + id;
  $("observed").textContent = n + " recorded M5+";
  $("sceneRates").innerHTML = getRows([
    "24h",
    ...[mu, ridge, tree, mix].map((v) =>
      v < 1e-5 ? v.toExponential(2) : v.toFixed(6),
    ),
  ]);
  const gain = n * Math.log(mix / tree) + tree - mix;
  const chance = (v) =>
    v < 0.0001 ? (100 * v).toPrecision(2) + "%" : (100 * v).toFixed(2) + "%";
  const gainPercent = (a, b) => num(100 * (a / b - 1), 2) + "%";
  $("localGain").textContent =
    "Mix minus CART in this cell was " +
    num(gain) +
    " nats. For the mix, clustering changed the chance of one or more events from " +
    chance(original) +
    " to " +
    chance(calibrated) +
    ".";
  const reason = [
    "No recent local reports and a low Soon rate led to a fixed spatial correction.",
    "An elevated Soon rate kept the changing inputs active despite no recent local reports.",
    "Recent reports within 100 km activated the model with changing inputs.",
  ][kind];
  const pair = evidence.scenes.rules[kind ? "dynamic" : "fixed"][rule];
  $("explanation").textContent =
    reason +
    " Ridge changed Soon’s count by " +
    gainPercent(ridge, mu) +
    ". Makoto changed ridge’s count by " +
    gainPercent(mix, ridge) +
    ". The strongest pair before clipping the sum was " +
    pair +
    ".";
}
function playFrame() {
  const s = scene(),
    t = s.frames[Number(slider.value)];
  $("sceneDay").textContent = dateLabel(t.day);
  slider.setAttribute("aria-valuetext", t.day + " UTC");
  $("sceneGain").textContent =
    "Worldwide mix minus CART " + num(t.globalGain, 4) + " nats";
  for (const [key, j] of [
    ["baseGrid", 3],
    ["mixGrid", 6],
  ]) {
    $(key).replaceChildren(
      ...t.rows.map((r, i) => {
        const b = document.createElement("button");
        const f = Math.min(1, Math.max(0, 1 + Math.log10(r[j]) / 6));
        b.style.backgroundColor =
          "hsl(" + (210 - 20 * f) + " 68% " + (9 + 62 * f) + "%)";
        const text =
          "Cell " +
          s.cells[i][0] +
          ", expected " +
          r[j].toPrecision(4) +
          ", recorded " +
          r[0];
        b.setAttribute("aria-label", text);
        b.title = text;
        b.dataset.i = i;
        if (r[0]) b.className = "recorded";
        b.onclick = () => inspectCell(i);
        b.onkeydown = (e) => {
          const k = {
            ArrowUp: -11,
            ArrowDown: 11,
            ArrowLeft: -1,
            ArrowRight: 1,
          }[e.key];
          if (!k) return;
          e.preventDefault();
          if (
            (k === -1 && i % 11 === 0) ||
            (k === 1 && i % 11 === 10) ||
            !$(key).children[i + k]
          )
            return;
          inspectCell(i + k);
          $(key).children[i + k].focus({ preventScroll: true });
        };
        return b;
      }),
    );
  }
  inspectCell(cellIndex);
}
function resetScene() {
  const s = scene();
  slider.max = s.frames.length - 1;
  slider.value = s.start;
  cellIndex = s.focus;
  playFrame();
}
$("scene").onchange = resetScene;
slider.oninput = playFrame;
$("recenter").onclick = resetScene;
resetScene();
