const $ = (id) => document.getElementById(id);
let wideQuery = null,
  revision = 0;
const A = JSON.parse($("data").textContent),
  { city: C, weekly: W, snap: S, maps: M } = A;
const methods = [
  "Soon · Poisson",
  "Soon · calibrated",
  "Two-part Makoto product",
  "Activity · Poisson",
  "Activity Makoto product",
  "Local ridge",
  "Local CART",
  "Local Makoto",
];
const counts = [
  "Soon",
  "Activity Makoto",
  "Two-part Makoto",
  "Sequence ridge",
  "Sequence CART",
  "Sequence Makoto",
  "Refit without history",
  "Regional Makoto",
  "Unrestricted Makoto",
];
const day = 86400000,
  rad = Math.PI / 180,
  R = 6371;
const n = (x) => x.toLocaleString("en-US"),
  pct = (x) =>
    x > 0.99995
      ? ">99.99%"
      : x < 0.0001
        ? "<0.01%"
        : (x * 100).toFixed(x < 0.1 ? 2 : 1) + "%",
  sig = (v, k = 6) => (v < 0 ? "−" : v > 0 ? "+" : "") + Math.abs(v).toFixed(k),
  mean = (x) => (x < 0.00005 ? "<0.0001" : x.toFixed(4)),
  row = (a, b, cls = "") =>
    `<div class="row ${cls}"><span>${a}</span><strong>${b}</strong></div>`;
const date = (t) =>
  new Date(t).toLocaleDateString("en-US", {
    timeZone: "UTC",
    month: "short",
    day: "numeric",
    year: "numeric",
  });
let mode = "snap",
  h = 7,
  city = 0,
  custom = null,
  s = "revised",
  idx = 0,
  m = 2,
  reveal = false,
  scene,
  activeCell,
  viewH = 7,
  viewS = "revised",
  phase = "replay",
  terrain;
function select(id, v) {
  for (const b of $(id).querySelectorAll("button"))
    b.setAttribute("aria-pressed", String(b.dataset.id === String(v)));
}
function bind(id, fn) {
  for (const b of $(id).querySelectorAll("button"))
    b.onclick = () => fn(b.dataset.id);
}
function options(id, labels) {
  labels.forEach((a, i) => $(id).add(new Option(a, i)));
}
options(
  "city",
  C.cities.map((c) => c.name),
);
options("model", methods);
$("city").add(new Option("Custom point", "custom"));
function center() {
  return mode === "snap" && custom ? custom : C.cities[city];
}
function gotoPoint(lat, lon) {
  if (
    !Number.isFinite(lat) ||
    !Number.isFinite(lon) ||
    Math.abs(lat) > 90 ||
    Math.abs(lon) > 180
  )
    return;
  custom = { lat, lon, name: "Custom point" };
  render();
}
$("point").onsubmit = (e) => {
  e.preventDefault();
  if (mode === "weekly" && wideQuery) {
    wideQuery($("lat").valueAsNumber, $("lon").valueAsNumber);
    return;
  }
  gotoPoint($("lat").valueAsNumber, $("lon").valueAsNumber);
};
$("city").onchange = () => {
  revision++;
  $("busy").textContent = "";
  if ($("city").value === "custom") {
    $("coords").open = true;
    gotoPoint(center().lat, center().lon);
    $("lat").focus();
  } else {
    city = +$("city").value;
    custom = city === 24 ? { ...C.cities[24], name: "Custom point" } : null;
    render();
  }
};
bind("mode", (v) => {
  revision++;
  $("busy").textContent = "";
  const last = C.horizons[h].dates[idx];
  if (city === 24 && v !== "weekly") city = 0;
  mode = v;
  if (v === "weekly") {
    h = 7;
    viewH = 7;
  }
  idx = C.horizons[h].dates.findLastIndex((d) => d <= last);
  render();
  if (v === "weekly" && wideQuery && custom && city !== 24)
    wideQuery(custom.lat, custom.lon);
});
bind("days", (v) => {
  const t = C.horizons[h].dates[idx];
  viewH = h = +v;
  idx = C.horizons[h].dates.findLastIndex((d) => d <= t);
  render();
});
bind("scenario", (v) => {
  viewS = s = v;
  render();
});
$("model").onchange = () => {
  m = +$("model").value;
  render(false);
};
function seek(i) {
  idx = Math.max(0, Math.min(i, C.horizons[h].dates.length - 1));
  render();
}
$("time").oninput = () => seek(+$("time").value);
$("back").onclick = () => seek(idx - 1);
$("next").onclick = () => seek(idx + 1);
$("reveal").onclick = () => {
  reveal = !reveal;
  render(false);
};
bind("examples", (kind) => {
  revision++;
  $("busy").textContent = "";
  custom = null;
  [idx, city] = W.cases[s][kind];
  reveal = true;
  activeCell = undefined;
  render(false);
});
bind("span", (v) => {
  viewH = +v;
  evidence();
});
bind("period", (v) => {
  phase = v;
  evidence();
});
bind("report", (v) => {
  viewS = v;
  evidence();
});
$("series").onclick = (e) =>
  seek(
    Math.round(
      ((C.horizons[h].dates.length - 1) * e.offsetX) / $("series").clientWidth,
    ),
  );
$("download").onclick = () => {
  const link = document.createElement("a");
  const url = URL.createObjectURL(
    new Blob([JSON.stringify(scene, null, 2)], { type: "application/json" }),
  );
  link.href = url;
  link.download =
    "Makoto-" + mode + "-" + scene.start.slice(0, 10) + "-" + h + "d.json";
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 3000);
};
for (const d of Object.values(S.days)) {
  let bytes = Uint8Array.from(atob(d.raw), (v) => v.charCodeAt(0)),
    data = new DataView(bytes.buffer);
  d.rates = Float64Array.from({ length: 130392 }, (_, i) =>
    data.getFloat32(4 * i, true),
  );
  d.delta = new Map(d.cells.map((c, i) => [c, d.updates[i]]));
}
function project(p, lat, lon) {
  const a = p.lat * rad,
    b = lat * rad,
    dl = (lon - p.lon) * rad;
  const x = Math.sin(dl) * Math.cos(b),
    y = Math.cos(a) * Math.sin(b) - Math.sin(a) * Math.cos(b) * Math.cos(dl);
  const chord = Math.hypot(x, y),
    d =
      R *
      Math.atan2(
        chord,
        Math.sin(a) * Math.sin(b) + Math.cos(a) * Math.cos(b) * Math.cos(dl),
      );
  return [(x * d) / (chord || 1), (-y * d) / (chord || 1), d];
}
function inverse(p, x, y) {
  const a = p.lat * rad,
    t = Math.hypot(x, y),
    r = t / R,
    c = Math.cos(r),
    z = Math.sin(r) / (t || 1);
  return [
    Math.asin(
      Math.min(1, Math.max(-1, c * Math.sin(a) - y * z * Math.cos(a))),
    ) / rad,
    ((p.lon +
      Math.atan2(x * z, c * Math.cos(a) + y * z * Math.sin(a)) / rad +
      540) %
      360) -
      180,
  ];
}
function query(p, h) {
  let d = S.days[h],
    total = 0,
    updated = 0,
    changed = 0,
    offset = 0,
    cells = [];
  for (const w of S.widths) {
    const lat = Math.asin((offset * 2 + w) / 130392 - 1) / rad;
    if (Math.abs(lat - p.lat) * R * rad <= 150.000001) {
      for (let j = 0; j < w; j++) {
        let id = offset + j,
          lon = ((j + 0.5) * 360) / w - 180;
        if (project(p, lat, lon)[2] > 150) continue;
        const value = d.rates[id],
          delta = d.delta.get(id);
        total += value;
        updated += delta ?? value;
        changed += Number(delta !== undefined);
        cells.push({ id, lat, lon, base: value, transfer: delta ?? value });
      }
    }
    offset += w;
  }
  return {
    base: total,
    adjusted: updated,
    changed,
    cells,
    q: d.q,
    p: -Math.expm1(-d.q * total),
    transfer: -Math.expm1(-d.q * updated),
  };
}
function context(p, method, variant) {
  const bands = A.bands[h][variant][method],
    edges = [0, ...A.cuts, 1],
    i = A.cuts.filter((e) => p >= e).length;
  const [size, sum, obs] = bands[i],
    a = sum / size,
    b = obs / size,
    limit = Math.max(0.00001, a, b) * 1.15;
  const bar = (x, kind) =>
    `<div class="track"><i class="${kind}" style="width:${(100 * x) / limit}%"></i></div>`;
  $("bandTitle").textContent = "How often did these odds hold?";
  $("band").innerHTML =
    `<p class="note">Worldwide in 2014–25 · ${methods[C.methods.indexOf(method)]} · ${h} days · ${edges[i] * 100}–${edges[i + 1] * 100}% band</p>` +
    (size
      ? row("Mean forecast", pct(a)) +
        bar(a, "forecast") +
        row("Recorded frequency", pct(b)) +
        bar(b, "") +
        `<p class="note">${n(obs)} of ${n(size)} location and date pairs had at least one M5+ report. Locations overlap. This global frequency cannot establish accuracy at the selected point.</p>`
      : "No historical examples in this band.") +
    "<details><summary>All probability bands</summary>" +
    row("Band · cases", "Forecast / recorded", "band") +
    bands
      .map(([j, x, y], k) =>
        row(
          edges[k] * 100 + "–" + edges[k + 1] * 100 + "% · " + n(j),
          j ? pct(x / j) + " / " + pct(y / j) : "—",
          "band" + (k === i ? " sel" : ""),
        ),
      )
      .join("") +
    "</details>";
  scene.historicalBand = {
    period: "2014–25",
    method,
    variant,
    low: edges[i],
    high: edges[i + 1],
    queries: size,
    sum,
    occupied: obs,
  };
}
function inspectCell(id) {
  const z = scene.cells.find((c) => c.id === id);
  activeCell = id;
  scene.selectedCell = id;
  $("cell").value = id;
  const shift = (z.sequence / z.Soon - 1) * 100;
  $("cellReadout").innerHTML =
    `Soon ${z.Soon.toPrecision(4)} → Makoto ${z.sequence.toPrecision(4)} <strong>(${sig(shift, 1)}%)</strong>` +
    (reveal ? ` · ${z.actual} recorded` : "");
}
$("cell").onchange = () => {
  inspectCell(+$("cell").value);
  draw();
};
function render(reset = true) {
  if (reset) reveal = false;
  const snap = mode === "snap",
    week = mode === "weekly",
    p = center(),
    panel = C.horizons[h],
    t = Date.parse(snap ? S.source.issue : panel.dates[idx]),
    end = t + h * day;
  const visible = {
    coords: snap || !!(week && wideQuery),
    days: !week,
    options: !snap,
    pick: mode === "replay",
    history: !snap,
    timeline: !snap,
    examples: week,
    compare: week,
  };
  for (const [id, v] of Object.entries(visible)) $(id).hidden = !v;
  $("maps").classList.toggle("twins", week);
  $("cellPanel").hidden = !week;
  $("map").style.cursor = snap ? "crosshair" : week ? "pointer" : "default";
  $("other").style.cursor = "pointer";
  $("city").lastElementChild.hidden = !snap;
  if ($("worldOption")) $("worldOption").hidden = !week;
  $("city").value = snap && custom ? "custom" : city;
  $("model").value = m;
  $("lat").value = +p.lat.toFixed(6);
  $("lon").value = +p.lon.toFixed(6);
  select("mode", mode);
  select("days", h);
  select("scenario", s);
  $("status").textContent = snap
    ? (Date.now() >= end ? "Expired · " : "Saved · ") +
      "Unscored · No live updates"
    : week && wideQuery
      ? "Historical · Worldwide weekly replay"
      : "Historical · 2026 replay";
  $("target").textContent = week
    ? "expected M5+ events within 150 km"
    : "chance of at least one M5+ event within 150 km";
  $("interval").textContent =
    date(t) + " to " + date(end) + " · 00:00 UTC (end excluded)";
  $("pos").textContent =
    Math.abs(p.lat).toFixed(3) +
    "°" +
    (p.lat < 0 ? "S" : "N") +
    "  " +
    Math.abs(p.lon).toFixed(3) +
    "°" +
    (p.lon < 0 ? "W" : "E");
  $("tag").textContent = week ? "Soon" : "150 km radius";
  $("tag2").textContent = "Sequence Makoto";
  scene = {
    mode,
    location: p,
    radiusKm: 150,
    minimumMagnitude: 5,
    start: new Date(t).toISOString(),
    endExclusive: new Date(end).toISOString(),
    days: h,
    reporting: snap ? "received" : s,
    caution: $("warning").textContent,
  };
  if (snap) {
    const z = query(p, h);
    scene.forecast = z;
    scene.source = S.source;
    scene.method = "Soon calibrated · archived q on FirstWeek";
    scene.reports = S.recent;
    $("score").textContent = pct(z.p);
    const cut = new Date(S.source.cut);
    const gap = Math.round((t - cut) / 60000);
    $("estimate").innerHTML =
      `<strong>Saved Soon estimate</strong> · ${mean(z.base)} expected events. USGS reports through ${date(cut)}, ${cut.toISOString().slice(11, 16)} UTC. The last ${gap} minutes are missing. Recent reports can be incomplete.`;
    const nr = S.recent.filter((r) => project(p, r[1], r[2])[2] <= 150).length;
    $("legend").innerHTML =
      `<b>●</b> Reported M4+ in the preceding seven days · ${nr} inside the ring. Select a point on the map to recenter.`;
    $("compareTitle").textContent = "Would smaller reports change it?";
    $("detail").innerHTML =
      row("Soon · calibrated", pct(z.p), "sel") +
      row("Experimental M3 adjustment", pct(z.transfer)) +
      row("Cells with M3 support", z.changed + " / " + z.cells.length) +
      `<p class="note">${z.changed ? "A locked Makoto multiplier uses prior M3.00–3.99 reports within 100 km of a cell." : "No smaller reports qualified. The base estimate is unchanged. Sparse reporting can hide activity."} This transfer lost to Soon in the 2014–25 count replay. The default stays with Soon.</p><details><summary>Where this estimate comes from</summary><p class="note">The public first-week model uses the available M4+ reports. The estimate sums counts at cell centers inside 150 km, then converts the total m to a chance using 1 − exp(−${z.q.toFixed(4)} × m). The historical 2026 factor adjusts for clustering. The saved inputs and model vintage differ from the replay. No outcome has been evaluated.</p></details>`;
    context(z.p, "soon", "revised");
  } else {
    const x = (week ? W : panel)[s][idx][city],
      value = x[week ? 5 : m],
      actual = panel.counts[idx][city],
      names = week ? counts : methods;
    scene.forecast = Object.fromEntries(names.map((name, i) => [name, x[i]]));
    scene.selected = names[week ? 5 : m];
    scene.unit = week ? "expected count" : "probability";
    $("time").max = panel.dates.length - 1;
    $("time").value = idx;
    $("time").setAttribute("aria-valuetext", date(t));
    $("next").disabled = idx === panel.dates.length - 1;
    $("back").disabled = idx === 0;
    $("step").textContent = idx + 1 + " / " + panel.dates.length;
    $("score").textContent = week ? mean(value) : pct(value);
    $("reveal").textContent = reveal ? "Hide outcome" : "Reveal outcome";
    $("outcome").textContent = reveal
      ? actual + " M5+ recorded within 150 km."
      : "";
    $("chartLabel").textContent = week
      ? "Weekly expected counts"
      : h + "-day chances · 2026";
    scene.reports = reveal
      ? A.events.filter((r) => t <= Date.parse(r[0]) && Date.parse(r[0]) < end)
      : [];
    if (reveal) scene.actual = actual;
    $("estimate").textContent =
      (week
        ? "Sequence Makoto · A mean count can exceed one."
        : "Forecasts use grid centers. Recorded outcomes use exact epicenters.") +
      (s === "delayed"
        ? " Simulated lags affect corrections. Soon stays fixed."
        : " The replay uses revised catalog records.");
    $("compareTitle").textContent = week
      ? "Expected events by model"
      : "Same circle, different forecasts";
    $("detail").innerHTML = names
      .map((name, i) =>
        row(
          name,
          week ? mean(x[i]) : pct(x[i]),
          i === (week ? 5 : m) ? "sel" : "",
        ),
      )
      .join("");
    $("legend").innerHTML =
      (week
        ? "<i>●</i> Larger amber marks mean higher expected counts on the same scale. "
        : "") +
      (reveal
        ? "<b>●</b> Reported M5+ in the selected window."
        : "Outcomes hidden.") +
      (week ? " Select an amber mark to compare that cell." : "");
    if (week) {
      const terms = W.terms[s][idx][city],
        cells = M.cells[city],
        means = M[s][idx][city],
        obs = M.counts[idx][city];
      scene.cells = cells.map((c, i) => ({
        ...c,
        Soon: means[i][0],
        sequence: means[i][1],
        actual: reveal ? obs[i] : undefined,
      }));
      $("cell").replaceChildren(...cells.map((c) => new Option(c.id, c.id)));
      const change = (c) => Math.abs(c.sequence - c.Soon);
      const largest = scene.cells.reduce((a, b) =>
        change(a) >= change(b) ? a : b,
      );
      inspectCell(
        !reset && cells.some((c) => c.id === activeCell)
          ? activeCell
          : largest.id,
      );
      scene.contributions = Object.fromEntries(
        W.groups.map((g, i) => [g, terms[i]]),
      );
      if (reveal) {
        const k = obs.reduce((x, y) => x + y, 0),
          gain = means.reduce(
            (g, [b, y], i) => g + obs[i] * Math.log(y / b) + b - y,
            0,
          );
        scene.gridScoreGain = gain;
        $("outcome").textContent +=
          ` ${k} in the mapped cells. ${k !== actual ? "Some cells cross the circle. " : ""}Score vs Soon ${sig(gain)} nats.`;
      }
      $("bandTitle").textContent = "What changed the count?";
      $("band").innerHTML =
        row("Activity Makoto starting mean", mean(x[1])) +
        W.groups.map((v, i) => row(v, sig(terms[i]))).join("") +
        row("Net change", sig(value - x[1]), "sel") +
        '<p class="note">The ridge step and seven groups of learned nonlinear functions add to the change in expected count. These are model contributions. They cannot establish a physical cause.</p>' +
        '<details><summary>Inspect a learned rule</summary><p class="note">In the 2026 fit, a weekly feature is max(0, 1.728515625 − x). Here x is 1.5 times the log ratio of today’s daily rate to its value seven days ago, rounded to half units and clipped to [−3.5, 4]. The feature falls to zero for x ≥ 2. Its first fitted weight is +0.054052. The fit also subtracts the linear component and applies scaling and caps. This feature alone cannot tell us the direction of the final adjustment.</p></details>';
      $("detail").innerHTML +=
        '<p class="note">The three examples rank all 1,200 city-weeks by the cell score change versus Soon, including empty cells. The middle case ranks 600th. These are descriptive examples.</p>';
    } else {
      context(value, C.methods[m], s);
      $("detail").innerHTML +=
        '<p class="note">The two-part model estimates first and repeat events separately. Products combine cell probabilities under an independence assumption. The local fit estimates the chance in a circle directly.</p>';
    }
  }
  $("score").classList.toggle("small", $("score").textContent.length > 6);
  draw();
  evidence();
}

function evidence() {
  select("span", viewH);
  select("period", phase);
  select("report", viewS);
  const z = A.seq[phase][viewS][viewH],
    k = z.target,
    rows = z.methods;
  const names = {
    Soon: "Soon",
    oldMakoto: "Two-part Makoto",
    halfMakoto: "Activity Makoto",
    adaptiveRegional: "Regional Makoto",
    "sequence-half-ridge": "Matched ridge",
    "sequence-half-cart": "Matched CART",
    "sequence-half-noHistory": "Without history",
    [k]: "Sequence Makoto",
  };
  $("sample").textContent =
    `${n(z.issues)} issues · ${n(z.events)} M5+ recorded · ${n(Math.round(rows[k].expected))} expected by sequence Makoto · nats per event`;
  const range = (v) => (v ? v.map((x) => sig(x, 5)).join(" to ") : "—");
  $("table").innerHTML = Object.entries(names)
    .map(([key, label]) => {
      const r = rows[key],
        ok = r.regionQuarter[0] > 0 && r.window?.[0] > 0;
      return (
        `<tr class="${key === k ? "focus" : ""}"><td>${label}</td><td>${sig(r.gain)}</td>` +
        (key === k
          ? '<td colspan="4">—</td>'
          : `<td class="${ok ? "up" : ""}">${sig(r.difference)}</td><td>${range(r.regionQuarter)}</td><td>${range(r.window)}</td><td>${r.yearsWon} / ${phase === "replay" ? 12 : 1}</td>`) +
        "</tr>"
      );
    })
    .join("");
  $("conclusion").textContent =
    `The separate M3 correction changed the two-part score by ${sig(A.micro[phase][viewH][viewS])} nats per event. It failed the count and calibration criteria at every horizon. A direct model for first events improved 30-day Brier loss in 2014–25, then lost to the two-part model in partial 2026.`;
}
function frame(id) {
  const c = $(id),
    k = c.getContext("2d"),
    w = c.clientWidth,
    h = c.clientHeight,
    dpr = Math.min(2, window.devicePixelRatio || 1);
  c.width = Math.round(w * dpr);
  c.height = Math.round(h * dpr);
  k.scale(dpr, dpr);
  return { c, k, w, h };
}
function plot() {
  const { w, h: H, k } = frame("series");
  if (!w) return;
  const week = mode === "weekly";
  const values = (week ? W : C.horizons[h])[s].map(
      (x) => x[city][week ? 5 : m],
    ),
    max = Math.max(1e-10, ...values);
  const px = (i) => 5 + ((w - 10) * i) / (values.length - 1),
    py = (i) => H - 6 - ((H - 14) * values[i]) / max;
  k.strokeStyle = "#7796a1";
  k.beginPath();
  k.moveTo(0, H - 5);
  k.lineTo(w, H - 5);
  k.stroke();
  k.strokeStyle = "#ffc07b";
  k.lineWidth = 1.7;
  k.beginPath();
  values.forEach((v, i) => k.lineTo(px(i), py(i)));
  k.stroke();
  k.strokeStyle = "#f7f8f4";
  k.beginPath();
  k.moveTo(px(idx), 0);
  k.lineTo(px(idx), H);
  k.stroke();
  k.fillStyle = "#f7f8f4";
  k.beginPath();
  k.arc(px(idx), py(idx), 4, 0, 2 * Math.PI);
  k.fill();
  $("chartLabel").textContent =
    (week ? "Mean counts" : "Chances") +
    " · 0 to " +
    (week ? mean(max) : pct(max));
}
let reliefKey = "",
  backdrop;
function relief(p, w, h, scale) {
  const key = [p.lat, p.lon, w, h, scale].join(",");
  if (reliefKey === key) return backdrop;
  reliefKey = key;
  const img = document.createElement("canvas");
  img.width = w;
  img.height = h;
  const k = img.getContext("2d"),
    a = k.createImageData(w, h),
    buf = a.data;
  function at(i, j) {
    return (
      terrain[4 * ((i & 4095) + 4096 * Math.min(2047, Math.max(0, j)))] - 127.5
    );
  }
  function elev(lat, lon) {
    const u = ((lon + 180) * 4096) / 360 - 0.5,
      v = ((90 - lat) * 2048) / 180 - 0.5,
      i = Math.floor(u),
      j = Math.floor(v),
      r = u - i,
      q = v - j;
    return (
      (1 - q) * ((1 - r) * at(i, j) + r * at(i + 1, j)) +
      q * ((1 - r) * at(i, j + 1) + r * at(i + 1, j + 1))
    );
  }
  const heights = new Float32Array(w * h);
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const pt = inverse(p, (x - w / 2) / scale, (y - h / 2) / scale);
      heights[y * w + x] = elev(pt[0], pt[1]);
    }
  const step = Math.max(1, Math.round(scale * 4));
  for (let i = 0; i < heights.length; i++) {
    const x = i % w,
      y = Math.floor(i / w),
      z = heights[i],
      land = z >= 0;
    const dx = x < step ? z : heights[i - step],
      dy = y < step ? z : heights[i - w * step];
    const shade = Math.tanh((2 * z - dx - dy) / 7),
      coast = z >= 0 !== dx >= 0 || z >= 0 !== dy >= 0;
    const v = land ? Math.min(1, z / 32) : Math.min(1, -z / 90);
    const b = coast ? 18 : shade * (land ? 36 : 18);
    const rgb = land
      ? [159 + 59 * v, 184 + 28 * v, 151 + 29 * v]
      : [36 - 24 * v, 101 - 67 * v, 121 - 65 * v];
    const dim = Math.hypot(x - w / 2, y - h / 2) / scale > 150 ? 0.83 : 1;
    for (let j = 0; j < 3; j++) buf[4 * i + j] = (rgb[j] + b) * dim;
    buf[4 * i + 3] = 255;
  }
  k.putImageData(a, 0, 0);
  backdrop = img;
  return img;
}
function paint(id, index) {
  const { c, k, w, h } = frame(id),
    p = center(),
    week = mode === "weekly";
  if (!w || !h) return;
  const scale = Math.min(w, h) / (week ? 442 : 454);
  if (terrain) k.drawImage(relief(p, w, h, scale), 0, 0, w, h);
  c.onclick =
    mode === "snap"
      ? (e) =>
          gotoPoint(
            ...inverse(
              p,
              (e.offsetX - w / 2) / scale,
              (e.offsetY - h / 2) / scale,
            ),
          )
      : null;
  const dot = (x, y, r, color, stroke, width = 1.5) => {
    k.beginPath();
    k.arc(x, y, r, 0, Math.PI * 2);
    k.fillStyle = color;
    k.fill();
    k.lineWidth = width;
    k.strokeStyle = stroke;
    k.stroke();
  };
  k.save();
  k.translate(w / 2, h / 2);
  dot(0, 0, 150 * scale, "rgba(245,241,201,.06)", "#172e3d66", 4);
  dot(0, 0, 150 * scale, "transparent", "#fffef3", 1.5);
  if (week) {
    c.onclick = (e) => {
      const distance = (cell) => {
        const [x, y] = project(p, cell.lat, cell.lon);
        return Math.hypot(
          e.offsetX - w / 2 - x * scale,
          e.offsetY - h / 2 - y * scale,
        );
      };
      const hit = scene.cells.reduce((a, b) =>
        distance(a) <= distance(b) ? a : b,
      );
      inspectCell(hit.id);
      draw();
    };
    for (const cell of scene.cells) {
      const [x, y] = project(p, cell.lat, cell.lon),
        v = index ? cell.sequence : cell.Soon;
      const radius = Math.min(23, 1.8 + 55 * Math.sqrt(v));
      dot(x * scale, y * scale, radius, "#ffab4fe0", "#853212", 1);
      if (cell.id === activeCell) {
        dot(x * scale, y * scale, radius + 4, "transparent", "#163241", 4);
        dot(x * scale, y * scale, radius + 4, "transparent", "white", 1.8);
      }
    }
  }
  for (const [, lat, lon, mag] of scene.reports) {
    const [x, y] = project(p, lat, lon);
    if (Math.abs(x) * scale < w / 2 && Math.abs(y) * scale < h / 2)
      dot(
        x * scale,
        y * scale,
        3 + Math.max(0, mag - 4) * 2.1,
        "#64ffc1",
        "#0b3f37",
      );
  }
  if (!week) {
    dot(0, 0, 5, "#fff", "#123543", 2);
    k.font = "600 14px -apple-system, sans-serif";
    k.textAlign = "center";
    const tw = k.measureText(p.name).width + 18;
    k.fillStyle = "#0d2a3c";
    k.fillRect(-tw / 2, -40, tw, 25);
    k.fillStyle = "#fff";
    k.fillText(p.name, 0, -22);
  }
  k.restore();
  if (!index || w > 500) {
    const len = 50 * scale;
    k.lineWidth = 2;
    k.strokeStyle = "#fff";
    k.fillStyle = "#fff";
    k.font = "600 11px monospace";
    k.shadowBlur = 3;
    k.shadowColor = "#001";
    k.beginPath();
    k.moveTo(w - 20 - len, h - 54);
    k.lineTo(w - 20 - len, h - 48);
    k.lineTo(w - 20, h - 48);
    k.lineTo(w - 20, h - 54);
    k.stroke();
    k.fillText("50 km", w - 20 - len / 2 - 16, h - 60);
  }
}
function draw() {
  paint("map", 0);
  if (mode === "weekly") paint("other", 1);
  if (mode !== "snap") plot();
}
let pending;
new ResizeObserver(() => {
  cancelAnimationFrame(pending);
  pending = requestAnimationFrame(draw);
}).observe($("maps"));
const image = new Image();
image.onload = () => {
  const c = document.createElement("canvas");
  c.width = 4096;
  c.height = 2048;
  const k = c.getContext("2d");
  k.drawImage(image, 0, 0);
  terrain = k.getImageData(0, 0, 4096, 2048).data;
  draw();
};
image.src = terrainImage;
render();
