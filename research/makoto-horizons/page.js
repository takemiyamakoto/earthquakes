const el = (id) => document.getElementById(id);
const text = (id, v) => (el(id).textContent = v);
const signed = (v, k = 6) =>
  (v < 0 ? "−" : v > 0 ? "+" : "") + Math.abs(v).toFixed(k);
const count = (x) => x.toLocaleString("en-US");
const range = (x) => (x ? signed(x[0]) + " to " + signed(x[1]) : "unavailable");
const row = (items, chosen = false) =>
  '<tr class="' +
  (chosen ? "chosen" : "") +
  '">' +
  items.map((k) => "<td>" + k + "</td>").join("") +
  "</tr>";
const choice = study.method + "-makoto";
const state = { days: "30", scenario: "revised", span: "30" };
let activeYear = 11,
  cellIndex = 49;
const modeName = () =>
  state.scenario === "revised" ? "Revised reports" : "Simulated delays";
function switcher(id, callback) {
  const buttons = Array.from(el(id).children);
  const mark = () =>
    buttons.forEach((b) =>
      b.setAttribute("aria-pressed", b.dataset.value === state[id]),
    );
  mark();
  for (const b of buttons)
    b.onclick = () => {
      state[id] = b.dataset.value;
      mark();
      callback();
    };
  return mark;
}
function timeline() {
  const s = state.scenario,
    h = state.days;
  const scale = el("study").value === "scale";
  const ref = el("ref").value;
  const names = {
    Soon: "Soon",
    ridge: "separate-ridge",
    cart: "separate-cart",
    earlierRidge: "priorRidge",
    earlierCART: "priorCart",
  };
  const alt = ["ridge", "cart", "noDaily"].includes(ref) ? "local_" + ref : ref;
  const yref = names[ref];
  const record = study.results.replay[s][h];
  const x = study.scale.replay[h][s];
  const years = [];
  for (const phase of ["replay", "extension"]) {
    const data = scale
      ? study.scale[phase][h][s].byYear
      : study.results[phase][s][h].years;
    for (const [year, r] of Object.entries(data)) {
      const diff = scale
        ? r.gains.local_mix - (ref === "Soon" ? 0 : r.gains[alt])
        : r[choice] - r[yref];
      years.push({ year, diff, n: r.events });
    }
  }
  const stats = scale
    ? x.normalizations.local.contrasts[ref]
    : record.methods[yref];
  const increment = scale ? stats.gain : stats.choiceMinus;
  const win = years.slice(0, 12).filter((x) => x.diff > 0).length;
  text("won", win + " of 12 years ahead");
  text(
    "exposure",
    count(record.events) + " M5+ events in " + count(record.issues) + " issues",
  );
  text("gain", signed(increment));
  el("gain").style.color = increment > 0 ? "var(--blue)" : "var(--rust)";
  text(
    "meaning",
    scale
      ? "The model redistributes Soon’s rates within each region using a daily forecast issued at the same midnight."
      : "The selected model learns two spatial corrections from earlier blocks, one for occupied cells and one for additional events.",
  );
  const bars = el("bars");
  const m = Math.max(...years.map((y) => Math.abs(y.diff)), 1e-7);
  const pos = Math.max(0, ...years.map((y) => y.diff / m));
  const neg = Math.max(0, ...years.map((y) => -y.diff / m));
  const factor = 73 / Math.max(1.22, pos + neg);
  const zero = 6 + Math.max(pos, 1.12 - neg) * factor;
  bars.style.setProperty("--zero", zero + "%");
  function chooseYear(i) {
    activeYear = i;
    [...bars.children].forEach((b, j) => {
      b.setAttribute("aria-pressed", i === j);
      b.tabIndex = i === j ? 0 : -1;
    });
    const y = years[i];
    el("annual").innerHTML =
      "<strong>" +
      y.year +
      (i === 12 ? " through Dec 21" : "") +
      "</strong><span>" +
      count(y.n) +
      " events</span><strong>" +
      signed(y.diff) +
      " nats per event</strong>";
  }
  bars.replaceChildren(
    ...years.map((y, i) => {
      const b = document.createElement("button");
      const length = Math.abs(y.diff / m) * factor;
      b.title = y.year + " · " + signed(y.diff) + " nats per event";
      b.setAttribute("aria-label", b.title);
      b.innerHTML =
        '<i class="' +
        (y.diff < 0 ? "loss" : "") +
        '" style="height:' +
        length +
        "%;top:" +
        (zero - (y.diff > 0 ? length : 0)) +
        '%"></i><span>' +
        y.year +
        '</span><span class="short">’' +
        y.year.slice(-2) +
        "</span>";
      b.onclick = () => chooseYear(i);
      b.onkeydown = (e) => {
        const j = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: 12 }[
          e.key
        ];
        if (j === undefined) return;
        e.preventDefault();
        if (j >= 0 && j < years.length) {
          chooseYear(j);
          bars.children[j].focus({ preventScroll: true });
        }
      };
      return b;
    }),
  );
  chooseYear(activeYear);
  const rg = scale ? stats.region : stats.pairedRegion;
  const w = scale ? stats.windows : stats.pairedWindow;
  text(
    "certainty",
    "Paired 95% ranges for the difference were " +
      range(rg) +
      " when resampling region-quarters and " +
      range(w) +
      " when resampling whole fitting periods. " +
      (Math.min(rg[0], w[0]) > 0
        ? "Both favor Makoto in this historical comparison."
        : Math.max(rg[1], w[1]) < 0
          ? "Both favor the reference in this historical comparison."
          : "These ranges leave the ranking uncertain.") +
      " The separate 2026 difference was " +
      signed(years.at(-1).diff) +
      " nats per event.",
  );
  el("extra").hidden = !(h === "7" && scale);
  const c = study.control.replay[s].methods;
  el("increments").innerHTML = [
    ["mix", "Makoto"],
    ["ridge", "Ridge"],
    ["cart", "CART"],
  ]
    .map(([k, name]) =>
      row(
        [
          name,
          signed(c[k].reduced),
          signed(c[k].reduced + c[k].increment),
          signed(c[k].increment),
        ],
        k === "mix",
      ),
    )
    .join("");
  text(
    "starting",
    "Makoto gained " +
      signed(c.ridge.extraMixIncrement) +
      " more than ridge from these inputs. Its weaker starting score left only " +
      signed(xForWeek(s)) +
      " nats per event between the full models.",
  );
}
function xForWeek(s) {
  return study.scale.replay["7"][s].normalizations.local.contrasts.ridge.gain;
}
function ridge() {
  const s = state.scenario,
    d = study.earlier[s],
    v = study.flat.replay[s];
  text(
    "share",
    "With " +
      modeName().toLowerCase() +
      ", the earlier daily ridge correction gained " +
      signed(d.ridge.gain) +
      " nats per event against Soon. That was " +
      ((100 * d.ridge.gain) / d.mixed.gain).toFixed(2) +
      "% of the earlier mix’s gain. Replacing folded Outlook with its linear control and refitting retained " +
      ((100 * v.flat.gain) / d.mixed.gain).toFixed(2) +
      "%.",
  );
  el("ablate").innerHTML = [
    ["noForecast", "Forecast comparisons"],
    ["noOutlook", "Outlook contrast alone"],
    ["noReports", "Recent reports"],
    ["noEngineered", "Sequence features alone"],
    ["noSpatial", "Spatial history"],
    ["noErrors", "Past errors alone"],
  ]
    .map(([k, name]) =>
      row([
        name,
        ...["1", "7", "30"].map((h) =>
          signed(study.refit.replay[h][s][k].fullMinus.gain),
        ),
      ]),
    )
    .join("");
}
function panel() {
  workedExample();
  const h = state.span,
    s = state.scenario,
    p = el("period").value;
  const r = study.results[p][s][h],
    m = r.methods;
  text("mode", modeName());
  text(
    "sample",
    count(r.issues) +
      " issues · " +
      count(r.cellIssues) +
      " cell forecasts · " +
      count(r.events) +
      " events",
  );
  const names = {
    Soon: "Soon",
    priorRidge: "Earlier ridge",
    priorCart: "Earlier CART",
    priorMix: "Earlier Makoto mix",
    anchor: "Common starting rate",
    "separate-ridge": "Two parts · ridge",
    "separate-cart": "Two parts · CART",
    "separate-makoto": "Two parts · Makoto",
    "direct-ridge": "Direct ridge",
    "direct-cart": "Direct CART",
    "direct-makoto": "Direct Makoto",
  };
  el("models").innerHTML = Object.entries(names)
    .map(([k, name]) =>
      row(
        [name, signed(m[k].gain), m[k].brier.toFixed(4), count(m[k].misses)],
        k === choice,
      ),
    )
    .join("");
  text(
    "decision",
    "The selected model gained " +
      signed(m["separate-ridge"].choiceMinus) +
      " against matched ridge and " +
      signed(m["separate-cart"].choiceMinus) +
      " against matched CART. " +
      (study.decision.passed[h]
        ? "This horizon passed the study’s historical reliability checks in both reporting scenarios."
        : "This horizon fell short of at least one reliability check across the two reporting scenarios.") +
      " Prospective performance is unknown.",
  );
  if (h === "1")
    text(
      "guard",
      "The separate test of leaving Soon’s top 5% unchanged covered only the longer horizons.",
    );
  else {
    const d = study.guard[p][h][s],
      v = d.models[d.candidate];
    text(
      "guard",
      "In a separate test we kept Soon’s highest 5% of cells unchanged and adjusted only the rest. That gave " +
        signed(v.gain) +
        " nats per event over Soon, compared with " +
        signed(m[choice].gain) +
        " for the full correction.",
    );
  }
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
  const residuals = m[choice].bands.map(([n, mu, z]) =>
    n ? (100 * (z - mu)) / n : null,
  );
  const limit = Math.max(0.001, ...residuals.map(Math.abs));
  el("calibration").innerHTML = residuals
    .map((v, i) => {
      const x = (50 * v) / limit;
      const bar =
        '<i class="' +
        (x < 0 ? "loss" : "") +
        '" style="width:' +
        Math.abs(x) +
        "%;left:" +
        (50 + Math.min(0, x)) +
        '%"></i>';
      const label =
        v === null ? "—" : (v < 0 ? "−" : "+") + Math.abs(v).toPrecision(3);
      return (
        "<small>" +
        edges[i] +
        "–" +
        edges[i + 1] +
        "%</small><div>" +
        bar +
        "</div><small>" +
        label +
        "</small>"
      );
    })
    .join("");
  text(
    "extent",
    "Observed minus forecast in percentage points. The center line is zero and the scale runs from −" +
      limit.toPrecision(3) +
      " to +" +
      limit.toPrecision(3) +
      ".",
  );
  el("bands").innerHTML = m[choice].bands
    .map(([n, mu, z], i) =>
      row([
        edges[i] + "–" + edges[i + 1],
        count(n),
        ...[mu, z].map((x) => (n ? ((100 * x) / n).toPrecision(4) + "%" : "—")),
      ]),
    )
    .join("");
}
function workedExample() {
  const t = study.trace;
  const f = t.forecast[state.scenario];
  el("workedRates").innerHTML = t.order
    .map((name, i) =>
      row(
        [
          name,
          (100 * f.chance[i]).toFixed(2) + "%",
          f.repeat[i].toFixed(4),
          f.count[i].toFixed(4),
        ],
        i === 2,
      ),
    )
    .join("");
  text(
    "workedDiff",
    modeName() +
      " · Makoto added " +
      (f.count[2] - f.count[0]).toFixed(4) +
      " expected events over ridge. The adjustment for repeats supplied " +
      (f.repeat[2] - f.repeat[0]).toFixed(4) +
      " of that increase. The catalog recorded " +
      t.recorded +
      " events. CART assigned the highest mean here.",
  );
  text(
    "inputs",
    t.chain.inputs.map((x, i) => "ABCD"[i] + " = " + x).join(" · "),
  );
  el("units").innerHTML = [
    "U = max(0, A − B + 2.625)",
    "V = max(0, A − B + U − 6.44140625)",
    "W = max(0, C − D + V + 2.08203125)",
  ]
    .map((name, i) =>
      row([name, t.chain.activated[i], signed(t.chain.coefficients[i])]),
    )
    .join("");
}
const slider = el("frame");
const current = () => study.scenes[state.days][el("scene").value];
const frame = () => current().frames[Number(slider.value)];
const offset = () => (state.scenario === "revised" ? 2 : 6);
const dateLabel = (v) =>
  new Date(v + "T00:00Z").toLocaleDateString("en-US", {
    month: "short",
    day: "numeric",
    timeZone: "UTC",
  });
const rate = (x) => (x >= 0.0001 ? x.toFixed(5) : x.toExponential(2));
function inspect(i) {
  cellIndex = i;
  for (const id of ["reduced", "complete"])
    [...el(id).children].forEach((b, j) => {
      b.setAttribute("aria-pressed", i === j);
      b.tabIndex = i === j ? 0 : -1;
    });
  const c = current().cells[i],
    z = frame().grid[i],
    o = offset();
  const pos = (x, ss) => Math.abs(x).toFixed(2) + "° " + ss[x < 0 ? 1 : 0];
  text("where", pos(c[1], "NS") + ", " + pos(c[2], "EW") + " · " + c[0]);
  text("actual", z[0] + " recorded M5+");
  el("rates").innerHTML = row([
    state.days + " days",
    ...[z[1], z[o + 1], z[o + 2], z[o + 3], z[o]].map(rate),
  ]);
  const gain = z[0] * Math.log(z[o] / z[o + 3]) + z[o + 3] - z[o];
  text(
    "local",
    "Adding the daily inputs changed this cell’s expected count by " +
      signed(100 * (z[o] / z[o + 3] - 1), 2) +
      "%. Its contribution was " +
      signed(gain) +
      " nats. The worldwide change on this issue was " +
      signed(frame().world[o === 2 ? 0 : 1], 4) +
      " nats.",
  );
}
function show() {
  const t = frame();
  text("date", dateLabel(t.date));
  slider.setAttribute("aria-valuetext", t.date + " UTC");
  text("mapMode", state.days + " days · " + modeName() + " · 2026");
  for (const [id, j] of [
    ["reduced", offset() + 3],
    ["complete", offset()],
  ]) {
    el(id).replaceChildren(
      ...t.grid.map((d, i) => {
        const button = document.createElement("button"),
          q = Math.max(0, Math.min(1, 1 + Math.log10(d[j]) / 5));
        button.style.backgroundColor =
          "hsl(" +
          (214 + 8 * q) +
          " " +
          (63 + 9 * q) +
          "% " +
          (95 - 62 * q) +
          "%)";
        if (d[0]) button.className = "event";
        button.dataset.index = i;
        button.title =
          "Cell " +
          current().cells[i][0] +
          ", expected " +
          rate(d[j]) +
          ", recorded " +
          d[0];
        button.setAttribute("aria-label", button.title);
        button.onclick = () => inspect(i);
        button.onkeydown = (e) => {
          const move = {
            ArrowUp: -11,
            ArrowDown: 11,
            ArrowLeft: -1,
            ArrowRight: 1,
          }[e.key];
          if (!move) return;
          e.preventDefault();
          if (
            (i % 11 === 10 && move === 1) ||
            (i % 11 === 0 && move === -1) ||
            !el(id).children[i + move]
          )
            return;
          inspect(i + move);
          el(id).children[i + move].focus({ preventScroll: true });
        };
        return button;
      }),
    );
  }
  inspect(cellIndex);
}
function reset() {
  slider.max = current().frames.length - 1;
  slider.value = current().start;
  cellIndex = 49;
  show();
}
function setStudy() {
  const scale = el("study").value === "scale";
  el("ref").querySelector('[value="noDaily"]').hidden = !scale;
  el("ref").value = scale ? "noDaily" : "Soon";
  timeline();
}
const markSpan = switcher("span", panel);
switcher("days", () => {
  state.span = state.days;
  markSpan();
  timeline();
  reset();
  panel();
});
switcher("scenario", () => {
  timeline();
  show();
  ridge();
  panel();
});
el("ref").onchange = timeline;
el("period").onchange = panel;
el("study").onchange = setStudy;
el("scene").onchange = reset;
slider.oninput = show;
el("reset").onclick = reset;
setStudy();
ridge();
panel();
reset();
