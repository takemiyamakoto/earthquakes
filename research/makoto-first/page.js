const $ = (id) => document.getElementById(id);
const put = (id, txt) => ($(id).textContent = txt);
const signed = (v, k = 6) =>
  (v > 0 ? "+" : v < 0 ? "−" : "") + Math.abs(v).toFixed(k);
const rng = (v) => signed(v[0]) + " to " + signed(v[1]);
const num = (n) => n.toLocaleString("en-US");
const pct = (v) => Number((100 * v).toPrecision(4)) + "%";
const row = (values, h = false) =>
  "<tr" +
  (h ? ' class="chosen"' : "") +
  ">" +
  values.map((x) => "<td>" + x + "</td>").join("") +
  "</tr>";
const state = {
  report: "revised",
  days: "30",
  span: "30",
  period: "replay",
  example: "worst",
  cell: 49,
  year: 12,
};
const label = () =>
  state.report === "revised" ? "Revised reports" : "Simulated delays";
const day = (d) =>
  new Date(d + "T00:00:00Z").toLocaleString("en-US", {
    timeZone: "UTC",
    month: "short",
    day: "numeric",
  });
const scene = () => record.scenes[state.example];
const frame = () => scene().frames[Number($("date").value)];
const selected = record.decision?.choice;
function segmented(id, fn) {
  const buttons = Array.from($(id).children);
  const update = () =>
    buttons.forEach((b) =>
      b.setAttribute("aria-pressed", b.dataset.value === state[id]),
    );
  buttons.forEach(
    (b) =>
      (b.onclick = () => {
        state[id] = b.dataset.value;
        update();
        fn();
      }),
  );
  update();
  return update;
}
function ocean() {
  const ctx = $("ocean").getContext("2d");
  const { grid, events, center } = record.relief;
  const terrain = Uint8Array.from(atob(grid.data), (c) => c.charCodeAt(0));
  const w = ctx.canvas.width,
    h = ctx.canvas.height;
  const img = ctx.createImageData(w, h);
  const lon0 = 165.5,
    lat0 = -14.4,
    deg = 13 / w;
  const pos = (lat, lon) => [
    w / 2 + (lon - lon0) / deg,
    h / 2 - (lat - lat0) / deg,
  ];
  function sample(i, j) {
    const x = Math.floor(i),
      y = Math.floor(j),
      k = y * grid.w + x;
    return (
      (terrain[k] * (1 - i + x) + terrain[k + 1] * (i - x)) * (1 - j + y) +
      (terrain[k + grid.w] * (1 - i + x) + terrain[k + grid.w + 1] * (i - x)) *
        (j - y)
    );
  }
  for (let j = 0; j < h; j++) {
    const py = ((90 - lat0 + (j - h / 2) * deg) * 2048) / 180 - grid.top - 0.5;
    for (let i = 0; i < w; i++) {
      const px =
        ((lon0 + (i - w / 2) * deg + 180) * 4096) / 360 - grid.left - 0.5;
      const v = sample(px, py) - 128;
      const slope = sample(px + 0.6, py + 0.6) - sample(px - 0.6, py - 0.6);
      const f = Math.min(38, Math.max(-36, slope * 2.3));
      const light = Math.min(1, Math.max(0, (v + 95) / 95));
      const step = Math.abs(v % 15) < 0.23 ? 9 : 0;
      const color =
        v >= 0
          ? [142 + f + v * 2, 163 + f + v * 2, 145 + f + v * 2]
          : [
              3 + 30 * light + f * 0.5,
              25 + 84 * light + f,
              40 + 91 * light + f,
            ];
      const k = (i + j * w) * 4;
      const edge = Math.min(1, Math.min(i, w - i, j, h - j) / 70);
      for (let ch = 0; ch < 3; ch++)
        img.data[k + ch] =
          (color[ch] + step) * edge + [10, 40, 51][ch] * (1 - edge);
      img.data[k + 3] = 255;
    }
  }
  ctx.putImageData(img, 0, 0);
  function line(x, y, u, v, c, weight = 1) {
    ctx.lineWidth = weight;
    ctx.strokeStyle = c;
    ctx.beginPath();
    ctx.moveTo(x, y);
    ctx.lineTo(u, v);
    ctx.stroke();
  }
  function text(str, x, y, color = "#c3e5e9", font = "23px Arial") {
    ctx.fillStyle = color;
    ctx.font = font;
    ctx.textBaseline = "middle";
    ctx.fillText(str, x, y);
  }
  ctx.setLineDash([8, 9]);
  for (const lon of [162, 165, 168, 171]) {
    const [x] = pos(0, lon);
    line(x, 45, x, h - 35, "#bfdddf45", 1.3);
    text(lon + "°E", x - 32, 30);
  }
  for (const lat of [-10, -13, -16, -19]) {
    const y = pos(lat, 0)[1];
    line(96, y, w - 16, y, "#bfdddf45", 1.3);
    text(-lat + "°S", 16, y);
  }
  const [x, y] = pos(...center);
  ctx.beginPath();
  ctx.ellipse(
    x,
    y,
    300 / 111.2 / Math.cos((center[0] * Math.PI) / 180) / deg,
    300 / 111.2 / deg,
    0,
    0,
    2 * Math.PI,
  );
  ctx.strokeStyle = "#b2f2deab";
  ctx.lineWidth = 2;
  ctx.setLineDash([11, 8]);
  ctx.stroke();
  ctx.setLineDash([]);
  for (const [lat, lon, mag] of events.slice().sort((a, b) => b[2] - a[2])) {
    const [cx, cy] = pos(lat, lon);
    ctx.beginPath();
    ctx.arc(cx, cy, 4 + (mag - 5) * 4, 0, 2 * Math.PI);
    ctx.fillStyle = "#9cfed6de";
    ctx.fill();
    ctx.strokeStyle = "#0b443d";
    ctx.lineWidth = 1.6;
    ctx.stroke();
  }
  const dx = 360 / 620 / deg,
    dy =
      (((2 * 620) / 130392) * 180) /
      Math.PI /
      Math.cos((center[0] * Math.PI) / 180) /
      deg;
  ctx.strokeStyle = "#fff";
  ctx.lineWidth = 3;
  ctx.strokeRect(x - dx / 2, y - dy / 2, dx, dy);
  line(x - dx / 2, y - dy / 2, x - 124, y - 171, "#ffffff", 2);
  line(x - 124, y - 171, 142, y - 171, "#ffffff", 2);
  text("12 events", 143, y - 210, "#fff", "bold 39px Arial");
  text("one forecast cell", 144, y - 142, "#fff", "25px Arial");
  text("V A N U A T U", x + 59, y + 253, "#d5e8ea", "24px Arial");
  text(
    "S O U T H   P A C I F I C",
    x + 114,
    146,
    "#b3d6db",
    "italic 23px Georgia",
  );
  const width = 200 / 111.2 / Math.cos((lat0 * Math.PI) / 180) / deg;
  line(w - 70 - width, h - 82, w - 70, h - 82, "#c3e5e9", 3);
  text("200 km", w - 70 - width / 2 - 42, h - 109);
}
function bars(id, entries, pick, onpick) {
  const node = $(id),
    pos = Math.max(...entries.map((b) => b.v), 0),
    neg = -Math.min(...entries.map((b) => b.v), 0);
  const scale = 0.87 / (pos + neg || 1),
    axis = 0.06 + pos * scale;
  node.style.setProperty("--axis", axis);
  function select(k) {
    Array.from(node.children).forEach((b, i) => {
      b.tabIndex = k === i ? 0 : -1;
      b.setAttribute("aria-pressed", k === i);
    });
    onpick(k);
  }
  node.replaceChildren(
    ...entries.map(({ v, title, short }, i) => {
      const b = document.createElement("button");
      b.title = title + " · " + signed(v);
      b.setAttribute("aria-label", b.title);
      b.innerHTML =
        '<i class="' +
        (v < 0 ? "loss" : "") +
        '" style="top:' +
        100 * (axis - Math.max(0, v) * scale) +
        "%;height:" +
        100 * Math.abs(v) * scale +
        '%"></i><span class="full">' +
        title +
        '</span><span class="tiny">' +
        short +
        "</span>";
      b.onclick = () => {
        select(i);
        b.focus({ preventScroll: true });
      };
      b.onkeydown = (e) => {
        const k = {
          ArrowLeft: i - 1,
          ArrowRight: i + 1,
          Home: 0,
          End: entries.length - 1,
        }[e.key];
        if (k === undefined) return;
        e.preventDefault();
        if (!node.children[k]) return;
        select(k);
        node.children[k].focus({ preventScroll: true });
      };
      return b;
    }),
  );
  select(pick);
}
function calc() {
  const f = frame(),
    v = f[state.report][state.cell],
    n = Number($("hypothesis").value);
  put("howMany", n + " event" + (n === 1 ? "" : "s"));
  put(
    "difference",
    signed(n * Math.log(v[6] / v[4]) + v[4] - v[6], 5) +
      " nats for Makoto relative to ridge",
  );
}
function restore() {
  $("hypothesis").value = frame().n[state.cell];
  calc();
}
function inspect(i) {
  state.cell = i;
  const f = frame(),
    v = f[state.report][i],
    n = f.n[i];
  for (const id of ["ridge", "previous"]) {
    Array.from($(id).children).forEach((b, j) => {
      b.setAttribute("aria-pressed", i === j);
      b.tabIndex = i === j ? 0 : -1;
    });
  }
  const [k, lat, lon] = scene().cells[i];
  put(
    "where",
    Math.abs(lat).toFixed(2) +
      "° " +
      (lat >= 0 ? "N" : "S") +
      ", " +
      Math.abs(lon).toFixed(2) +
      "° " +
      (lon >= 0 ? "E" : "W") +
      " · " +
      k,
  );
  put("observed", n + " recorded M5+");
  const names = [
    "Soon",
    "Earlier ridge",
    "Matched ridge",
    "Previous Makoto",
    "New activity model",
  ];
  $("cell").innerHTML = names
    .slice(0, v.length / 2)
    .map((name, j) =>
      row([name, v[2 * j].toPrecision(5), pct(v[2 * j + 1])], j === 3),
    )
    .join("");
  put(
    "local",
    "Makoto changed ridge’s expected count by " +
      signed(100 * (v[6] / v[4] - 1), 2) +
      "%. With " +
      n +
      " recorded, the score difference in this cell was " +
      signed(n * Math.log(v[6] / v[4]) + v[4] - v[6], 5) +
      " nats.",
  );
  $("hypothesis").max = Math.max(30, n);
  restore();
}
function maps() {
  const f = frame();
  for (const [id, k] of [
    ["ridge", 4],
    ["previous", 6],
  ]) {
    $(id).replaceChildren(
      ...f[state.report].map((v, i) => {
        const b = document.createElement("button"),
          q = Math.max(0, Math.min(1, 1 + 0.25 * Math.log10(v[k])));
        b.style.backgroundColor =
          "hsl(" +
          (37 - 27 * q) +
          " " +
          (68 + 14 * Math.sin(q * Math.PI)) +
          "% " +
          (90 - 52 * q) +
          "%)";
        b.title =
          "Cell " +
          scene().cells[i][0] +
          " · " +
          v[k].toPrecision(5) +
          " expected · " +
          f.n[i] +
          " recorded";
        b.setAttribute("aria-label", b.title);
        b.classList.toggle("recorded", f.n[i] > 0);
        b.onclick = () => inspect(i);
        b.onkeydown = (e) => {
          const move = {
            ArrowLeft: -1,
            ArrowRight: 1,
            ArrowDown: 11,
            ArrowUp: -11,
          }[e.key];
          if (!move) return;
          e.preventDefault();
          if (
            !$(id).children[i + move] ||
            (move === 1 && i % 11 === 10) ||
            (move === -1 && i % 11 === 0)
          )
            return;
          inspect(i + move);
          $(id).children[i + move].focus({ preventScroll: true });
        };
        return b;
      }),
    );
  }
  inspect(state.cell);
}
function timeline() {
  const r = record.previous[state.report],
    d = r.comparisons.matched;
  put("monthGain", signed(d.total.gain, 3) + " nats in partial 2026");
  put(
    "monthWins",
    "Makoto ahead on " +
      d.positiveIssues +
      " of 11 issues · " +
      num(r.events) +
      " events",
  );
  const groups = record.bridge[state.report].matchedToMakoto;
  $("groups").innerHTML = Object.entries({
    zero: "0",
    one: "1",
    twoToFour: "2–4",
    fiveToNine: "5–9",
    tenPlus: "10 or more",
    total: "All",
  })
    .map(([k, title]) =>
      row(
        [title, signed(groups[k].count, 3), signed(groups[k].binary, 3)],
        k === "total",
      ),
    )
    .join("");
  put(
    "why",
    "In the 11 cell forecasts with ten or more events, the count score fell by " +
      Math.abs(groups.tenPlus.count).toFixed(3) +
      " nats. The rest of the grid gained " +
      signed(groups.total.count - groups.tenPlus.count, 3) +
      ". Across all cells Makoto’s binary log score improved.",
  );
  put(
    "earlierLoss",
    "The two-part Makoto forecast also finished " +
      Math.abs(r.comparisons.prior.total.gain).toFixed(3) +
      " nats behind the earlier ridge. Before fitting the two-part model, we kept only one quarter of that ridge model’s log adjustment to Soon. In cells with a Soon rate of at least 0.001 per day or a recent nearby M4+ report, this change cost " +
      Math.abs(r.steps.shrinkDynamic.gain).toFixed(3) +
      " nats. The matched comparison above starts after this step.",
  );
  bars(
    "months",
    d.issues.map((v, i) => ({
      v: v[3],
      title: day(scene().frames[i].date),
      short: i + 1,
    })),
    Number($("date").value),
    (i) => {
      const v = d.issues[i];
      $("date").value = i;
      put("when", day(frame().date) + ", 2026");
      $("date").setAttribute("aria-valuetext", frame().date);
      put(
        "issue",
        day(frame().date) +
          " · " +
          num(v[1]) +
          " events worldwide · " +
          signed(v[3], 3) +
          " nats on counts and " +
          signed(v[9], 3) +
          " nats on occupancy.",
      );
      maps();
    },
  );
}
function focusExample() {
  state.cell = 49;
  $("date").value = scene().start;
  timeline();
}

const labels = {
  Soon: "Soon",
  priorRidge: "Earlier ridge",
  priorCart: "Earlier CART",
  oldRidge: "Two-part ridge",
  oldCart: "Two-part CART",
  oldMakoto: "Previous Makoto",
  newRidge: "Matched ridge",
  newCart: "Matched CART",
  selected: "Selected Makoto",
};
function options(id, names, pick) {
  $(id).replaceChildren(
    ...Object.entries(names).map(
      ([v, name]) => new Option(name, v, false, pick === v),
    ),
  );
}
function omit() {
  const z = record.reversal[state.report],
    r = z.rows[Number($("omit").value)],
    n = record.reversal.events - r.events;
  const difference = (k) => r.gains.halfMakoto - r.gains[k];
  const remaining = (k) => (z.comparisons[k].total - difference(k)) / n;
  $("remaining").innerHTML = [
    ["priorRidge", "Earlier"],
    ["oldRidge", "Two-part"],
    ["halfRidge", "Matched"],
  ]
    .map(([id, name]) =>
      row(
        [name, signed(z.comparisons[id].perEvent), signed(remaining(id))],
        id === "halfRidge",
      ),
    )
    .join("");
  put(
    "swing",
    "The " +
      day(r.issue) +
      " issue contributed " +
      signed(difference("halfRidge"), 3) +
      " of " +
      signed(z.comparisons.halfRidge.total, 3) +
      " total nats against matched ridge. With " +
      num(n) +
      " events left, " +
      (remaining("halfRidge") < 0
        ? "matched ridge leads."
        : "Makoto stays ahead."),
  );
}
function comparison() {
  if (record.reversal) omit();
  const h = state.days,
    s = state.report,
    adaptive = $("model").value === "adaptive",
    ref = $("control").value;
  const alias = adaptive
    ? {
        oldRidge: "separate-ridge",
        oldCart: "separate-cart",
        oldMakoto: "separate-makoto",
        selected: "local-makoto",
        newRidge: "local-ridge",
        newCart: "local-cart",
      }
    : {
        selected: selected + "Makoto",
        newRidge: selected + "Ridge",
        newCart: selected + "Cart",
      };
  const key = (k) => alias[k] || k;
  function data(period) {
    const a = record.adaptive[period][s][h],
      r = record.study?.[period][h][s];
    const v = adaptive ? a.local.comparisons[key(ref)] : r.methods[key(ref)];
    const series = Object.entries(adaptive ? a.years : r.years).map(
      ([year, d]) => {
        const val = (k) =>
          adaptive ? d[key(k)] : d.gains[record.decision.order.indexOf(key(k))];
        return {
          title: year,
          short: "’" + year.slice(2),
          n: d.events,
          v: val("selected") - val(ref),
        };
      },
    );
    return {
      series,
      delta: adaptive ? v.delta : v.change,
      reg: adaptive ? v.regionQuarter : v.regions,
      block: adaptive ? v.period : v.blocks,
      issues: a.issues,
      events: a.events,
      gain: (k) => (adaptive ? a.gains[key(k)] : r.methods[key(k)].gain),
    };
  }
  const main = data("replay"),
    last = data("extension");
  const series = main.series.concat(last.series);
  const positive = main.series.filter((x) => x.v > 0).length;
  put("legend", label());
  put(
    "studyText",
    adaptive
      ? "Makoto learns from disagreements between forecasts while preserving each region’s total. Its inputs include earlier Makoto outputs."
      : "Makoto learns separate shifts in cells where Soon’s daily rate is above three times the local steady level. Its starting forecast combines the previous Makoto and earlier ridge.",
  );
  put("total", signed(main.delta) + " nats per event");
  put(
    "n",
    positive +
      " of 12 years ahead · " +
      num(main.events) +
      " events · " +
      num(main.issues) +
      " issues",
  );
  bars("years", series, state.year, (i) => {
    state.year = i;
    const y = series[i];
    put(
      "selectedYear",
      y.title +
        (i === 12 ? " (partial)" : "") +
        " · " +
        num(y.n) +
        " events · " +
        signed(y.v) +
        " nats per event against " +
        labels[ref] +
        ".",
    );
  });
  const clear = Math.min(main.reg[0], main.block[0]) > 0;
  put(
    "uncertainty",
    "2014–25 paired 95% ranges were " +
      rng(main.reg) +
      " using region-quarters and " +
      rng(main.block) +
      " using complete two-year periods. " +
      (clear
        ? "Both favor Makoto."
        : Math.max(main.reg[1], main.block[1]) < 0
          ? "Both favor the reference."
          : "They leave the ranking uncertain.") +
      " The 2026 difference was " +
      signed(last.delta) +
      ".",
  );
  $("ledger").innerHTML = Object.entries(labels)
    .map(([k, name]) =>
      row([name, signed(main.gain(k)), signed(last.gain(k))], k === "selected"),
    )
    .join("");
  put(
    "limit",
    adaptive
      ? "The regional model failed the overall reliability test. Its 30-day lead over matched ridge survived both main checks. The advantage over matched CART remained uncertain."
      : record.decision.passed.count[h]
        ? "This horizon passed the historical count checks. Prospective performance is unknown."
        : "At least one required historical count comparison failed for this horizon. No prospective claim follows.",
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
function calibration() {
  const h = state.span,
    s = state.report,
    p = state.period;
  const x = record.study[p][h][s],
    m = x.methods,
    chosen = $("conversion").value,
    b = m[chosen].bands;
  const group = m[chosen],
    k = selected + "Makoto";
  put("assumption", label());
  put("occupied", num(Math.round(group.occupied)) + " expected occupied");
  put(
    "actual",
    num(x.occupied) + " occupied in " + num(x.cells) + " forecasts",
  );
  const differences = b.map(([n, e, z]) => (n ? (100 * (z - e)) / n : null));
  const max = Math.max(0.0001, ...differences.map(Math.abs));
  $("plot").innerHTML = differences
    .map((v, j) => {
      const a = (50 * v) / max;
      return (
        "<small>" +
        edges[j] +
        "–" +
        edges[j + 1] +
        '%</small><div><i class="' +
        (a < 0 ? "loss" : "") +
        '" style="left:' +
        (50 + Math.min(0, a)) +
        "%;width:" +
        Math.abs(a) +
        '%"></i></div><small>' +
        (v === null ? "—" : (v < 0 ? "−" : "+") + Math.abs(v).toPrecision(3)) +
        "</small>"
      );
    })
    .join("");
  put(
    "plotKey",
    "Observed minus forecast, in percentage points. Zero is in the center. The scale extends to ±" +
      max.toPrecision(3) +
      " points. High-probability groups can contain very few cases.",
  );
  $("bands").innerHTML = b
    .map(([n, e, z], i) =>
      row([
        edges[i] + "–" + edges[i + 1],
        num(n),
        n ? pct(e / n) : "—",
        n ? pct(z / n) : "—",
      ]),
    )
    .join("");
  $("compare").innerHTML = Object.entries(conversions)
    .map(([id, name]) =>
      row([name, m[id].brier.toFixed(4), m[id].log.toFixed(2)], chosen === id),
    )
    .join("");
  const v = m.oldMakoto;
  put(
    "calibrationText",
    "Compared with previous Makoto, the new first-event model changed Brier loss by " +
      signed(-v.brierSaved, 4) +
      " per million forecasts. Its binary log gain was " +
      signed(v.logGain) +
      " nats per occupied cell. " +
      (record.decision.passed.robust[h]
        ? "Both measures cleared the robustness checks."
        : "This horizon did not clear all calibration checks across both periods and report conditions."),
  );
  const c = record.calibration[p][h][s].makoto;
  put(
    "spline",
    "An independent smooth calibration of the previous Makoto forecasts kept counts fixed. It moved the Brier loss from " +
      c.original[0].toFixed(4) +
      " to " +
      c.curve[0].toFixed(4) +
      " and the sum of absolute band errors per occupied cell from " +
      pct(c.original[2]) +
      " to " +
      pct(c.curve[2]) +
      ".",
  );
  const t = record.trace.result[s];
  const periods = ["replay", "extension"].map(
    (phase) => record.groups[phase][s].groups.high,
  );
  $("upper").innerHTML = periods
    .map((g, j) =>
      row([
        j ? "2026" : "2014–25",
        g.methods.oldMakoto.probability.toFixed(1),
        g.methods.halfMakoto.probability.toFixed(1),
        g.occupied + " of " + g.cells,
      ]),
    )
    .join("");
  put(
    "transfer",
    "The lower estimates missed too many occupied cells in 2014–25. They were closer in partial 2026. This small group alone saved " +
      periods[1].gains.oldMakoto[0].toFixed(3) +
      " Brier points per million forecasts, measured across the entire grid. The short replay offers little evidence that this change will last.",
  );
  put(
    "trace",
    "At the September 28, 2026 issue, the new activity model expected " +
      t.issuedMean.toPrecision(5) +
      " events in cell 49330 over 30 days. A Poisson model gives " +
      pct(t.ceiling) +
      " for at least one event. Allowing for clustering, Makoto multiplied that chance by " +
      t.q[2].toFixed(3) +
      " to give " +
      pct(t.probabilities[2]) +
      ". At the same expected count, ridge gave " +
      pct(t.probabilities[0]) +
      " and CART gave " +
      pct(t.probabilities[1]) +
      ". All three assigned a very small chance here.",
  );
}
const conversions = {
  Soon: "Soon",
  oldMakoto: "Previous Makoto",
  [selected + "MarkRidge"]: "Ridge first events",
  [selected + "MarkCart"]: "CART first events",
  [selected + "Makoto"]: "Makoto first events",
  [selected + "Poisson"]: "Poisson",
};
function startup() {
  ocean();
  const { selected: unused, ...refs } = labels;
  options("control", refs, "newRidge");
  options("conversion", conversions, selected + "Makoto");
  if (!record.study) {
    $("model").options[1].disabled = true;
    $("calibration").hidden = true;
    $("sensitivity").hidden = true;
  } else {
    $("omit").replaceChildren(
      ...record.reversal.revised.rows.map(
        (r, i) =>
          new Option(
            day(r.issue) + ", 2026",
            i,
            false,
            r.issue === "2026-05-31",
          ),
      ),
    );
    $("omit").onchange = omit;
  }
  const mark = segmented("span", calibration);
  segmented("report", () => {
    timeline();
    comparison();
    if (record.study) calibration();
  });
  segmented("days", () => {
    state.span = state.days;
    mark();
    comparison();
    if (record.study) calibration();
  });
  segmented("period", calibration);
  segmented("example", focusExample);
  $("date").oninput = timeline;
  $("hypothesis").oninput = calc;
  $("restore").onclick = restore;
  $("control").onchange = comparison;
  $("model").onchange = comparison;
  $("conversion").onchange = calibration;
  focusExample();
  comparison();
  if (record.study) calibration();
}
startup();
