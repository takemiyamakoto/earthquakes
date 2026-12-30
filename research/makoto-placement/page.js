"use strict";
const el = (id) => document.getElementById(id),
  data = JSON.parse(el("data").textContent),
  R = 6371,
  rad = Math.PI / 180,
  num = (x) => x.toLocaleString("en-US"),
  signed = (v, d = 6) => (v > 0 ? "+" : "") + v.toFixed(d),
  pct = (v) => Number((100 * v).toPrecision(3)) + "%",
  fmt = (v) => Number(v.toPrecision(4)).toString(),
  coords = (r) =>
    Math.abs(r.lat).toFixed(2) +
    "° " +
    (r.lat < 0 ? "S" : "N") +
    "  " +
    Math.abs(r.lon).toFixed(2) +
    "° " +
    (r.lon < 0 ? "W" : "E");
const terrainImage = "data:image/png;base64,@@PNG@@";
let mode = "revised",
  week = 0,
  selected = 0,
  order = [],
  issue,
  terrain,
  reliefKey,
  backdrop;
function on(id, event, fn) {
  el(id).addEventListener(event, fn);
}
function label(id, value) {
  el(id).textContent = value;
}
function toggle(group, key, value) {
  for (const b of el(group).querySelectorAll("button"))
    b.setAttribute("aria-pressed", +b.dataset[key] === value);
}
function era() {
  mode = el("mode").value;
  const list = data.weeks[mode];
  order = list
    .map((r, i) => i)
    .sort((a, b) => list[a].total - list[b].total || a - b);
  const peak = Math.max(...list.map((x) => Math.abs(x.total)));
  el("ticks").replaceChildren(
    ...list.map((x) => {
      const z = document.createElement("i"),
        h = (19 * x.total) / peak;
      z.className = h < 0 ? "negative" : "";
      z.style.height = Math.max(1, Math.abs(h)) + "px";
      z.style.transform = "translateY(" + -h / 2 + "px)";
      return z;
    }),
  );
  choose(issue ? week : order[24]);
  budget();
  evidence();
}
data.locals.cities.forEach((c, i) =>
  el("site").add(new Option(c.name + " · 150 km", i)),
);
on("site", "change", () => choose(week));
function choose(j) {
  week = j;
  issue = data.weeks[mode][j];
  const site = +el("site").value;
  if (site >= 0) {
    const a = data.locals;
    const cells = a[mode][j][site].map(
      (
        [
          a,
          ra,
          p,
          observed,
          rb,
          b = a,
          q = p,
          linear = 0,
          nonlinear = 0,
          offset = 0,
          x,
        ],
        i,
      ) => ({
        ...data.locals.centers[site][i],
        a,
        b,
        p,
        q,
        ra,
        rb,
        observed,
        linear,
        nonlinear,
        offset,
        x,
      }),
    );
    issue = { ...issue, ...a.cities[site], cells, exact: a.observed[j][site] };
  }
  const mass = issue.cells.reduce((sum, r) => sum + r.a, 0);
  const linearMass = issue.cells.reduce(
    (sum, r) => sum + r.a * Math.exp(r.linear),
    0,
  );
  for (const r of issue.cells)
    r.ridge = issue.name
      ? (data.ridge[mode][j][r.id] ?? r.a)
      : (r.a * Math.exp(r.linear) * mass) / linearMass;
  el("week").value = j;
  const date = new Date(data.ranks.days[j] + "T00:00Z");
  const stamp = (dt) =>
    dt.toLocaleDateString("en-GB", {
      day: "numeric",
      month: "short",
      timeZone: "UTC",
    });
  const period =
    stamp(date) + " – " + stamp(new Date(+date + 7 * 86400000)) + " 2026";
  label("when", period);
  el("week").setAttribute("aria-valuetext", period);
  label(
    "weekLabel",
    "Week " + (week + 1) + " of 50 · 00 UTC to 00 UTC, end excluded",
  );
  label("delta", signed(issue.total, 3) + " nats");
  toggle("cases", "case", order.indexOf(j));
  Array.from(el("ticks").children).forEach((b, i) =>
    b.toggleAttribute("data-current", i === j),
  );
  el("prev").disabled = j === 0;
  el("next").disabled = j === 49;
  label("position", coords(issue));
  label("origin", issue.name ? "City center" : "Prior origin");
  if (issue.name)
    label(
      "source",
      issue.cells.filter((r) => r.x).length +
        " of " +
        issue.cells.length +
        " centers eligible",
    );
  else
    label(
      "source",
      "Earlier report · M" +
        +issue.magnitude.toFixed(2) +
        " · " +
        (issue.age * 24).toFixed(1) +
        " hours before issue",
    );
  const rows = issue.cells;
  el("cell").replaceChildren(
    ...rows.map((r, i) => new Option("Cell " + r.id, i)),
  );
  const top = rows.reduce(
    (p, v, i) =>
      Math.abs(v.b - v.a) > Math.abs(rows[p].b - rows[p].a) ? i : p,
    0,
  );
  const total = (k) => rows.reduce((v, r) => v + r[k], 0);
  label("left", fmt(total("a")) + " expected");
  label("right", fmt(total("b")) + " expected");
  if (issue.name)
    label(
      "scope",
      "Each map shows all centers within 150 km of " +
        issue.name +
        ". An allocation group can span the boundary. Its sum is fixed, even when the count inside the circle changes. The bars and example choices use worldwide scores.",
    );
  else
    label(
      "scope",
      "These " +
        rows.length +
        " centers form the group with the largest total absolute change this week. Groups use centers within 150 km of a recent M4+ report. " +
        num(130392 - issue.active) +
        " centers worldwide lie outside all groups and keep their sequence estimate. The three examples rank full-grid changes across weeks, with Middle at position 25.",
    );
  focusCell(top);
}
function focusCell(i) {
  selected = i;
  el("cell").value = i;
  const r = issue.cells[i],
    pair = (a, b) => a + " → " + b;
  label("mean", pair(fmt(r.a), fmt(r.b)));
  label("prob", pair(pct(r.p), pct(r.q)));
  label("rank", pair(num(r.ra), num(r.rb)));
  const outcome = el("reveal").checked
    ? " This cell recorded " +
      r.observed +
      ". The displayed cells recorded " +
      issue.cells.reduce((v, r) => v + r.observed, 0) +
      " in total." +
      (issue.name
        ? " A circle based on exact epicenters counted " +
          issue.exact +
          ". Boundary cells can straddle the circle."
        : "")
    : "";
  const difference = (a, b) =>
    Math.abs(b / a - 1) < 1e-10
      ? "unchanged"
      : signed((b / a - 1) * 100, 3) + "%";
  const shift = r.x
    ? "After normalization, ridge alone gives " +
      fmt(r.ridge) +
      " expected events (" +
      difference(r.a, r.ridge) +
      " vs sequence). With the nonlinear Makoto correction the count is " +
      fmt(r.b) +
      " (" +
      difference(r.ridge, r.b) +
      " vs ridge)."
    : "This center lies outside all active groups. Its estimate is unchanged. Other cells moving can still change its rank.";
  label("explanation", coords(r) + " · " + shift + outcome);
  if (!r.x) {
    label(
      "formula",
      "Without a qualifying earlier report within 150 km, this center keeps its original count and probability.",
    );
    label("fields", "");
    draw();
    return;
  }
  label(
    "formula",
    "Log change = linear term (" +
      signed(r.linear) +
      ") plus nonlinear term (" +
      signed(r.nonlinear) +
      "), clipped together to ±0.72, then shifted by " +
      signed(r.offset ?? issue.offset) +
      " to preserve the group total. The resulting count multiplier is " +
      (r.b / r.a).toFixed(5) +
      ".",
  );
  label(
    "fields",
    "Transformed inputs · " +
      r.x.map((x, i) => data.weeks.fields[i] + " " + x / 8).join("  /  "),
  );
  draw();
}
on("mode", "change", era);
on("prev", "click", () => choose(week - 1));
on("next", "click", () => choose(week + 1));
on("week", "input", () => choose(+el("week").value));
on("reveal", "change", () => focusCell(selected));
on("cell", "change", () => focusCell(+el("cell").value));
for (const b of el("cases").children)
  b.onclick = () => choose(order[+b.dataset.case]);
function budget() {
  const k = +el("area").value,
    events = el("unit").value === "events",
    rows = data.ranks[mode],
    weeks = data.weeks[mode];
  const hits = [0, 0, 0, 0];
  let total = 0,
    entered = 0,
    left = 0;
  rows.forEach((week, i) =>
    week.forEach((r, j) => {
      const n = events ? r[1] : 1,
        rank = weeks[i].ranks[j];
      total += n;
      [r[2], r[3], r[4], rank].forEach((v, p) => {
        if (v <= k) hits[p] += n;
      });
      if (r[4] <= k && rank > k) left += n;
      if (r[4] > k && rank <= k) entered += n;
    }),
  );
  toggle("presets", "area", k);
  label(
    "budget",
    num(k) + " cells per week · " + pct(k / 130392) + " of the globe",
  );
  el("bars").innerHTML = ["Soon", "Activity", "Sequence", "Makoto placement"]
    .map(
      (key, i) =>
        `<div class="bar"><span>${key}</span><div class="track"><i style="width:${(100 * hits[i]) / total}%"></i></div><strong>${num(hits[i])} in · ${num(total - hits[i])} missed</strong></div>`,
    )
    .join("");
  label(
    "change",
    "Of " +
      num(total) +
      (events ? " recorded events" : " occupied cell-weeks") +
      ", placement picked up " +
      entered +
      " and lost " +
      left +
      " compared with sequence (" +
      signed(entered - left, 0) +
      " net). The gain in count score can come from cells already inside the chosen area.",
  );
}
on("area", "input", budget);
on("unit", "change", budget);
for (const b of el("presets").children)
  b.onclick = () => {
    el("area").value = b.dataset.area;
    budget();
  };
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
function draw() {
  if (!terrain) return;
  const w = 520,
    h = 342,
    scale = 0.975,
    rows = issue.cells;
  const base = relief(issue, w, h, scale),
    peak = Math.max(...rows.flatMap((r) => [r.a, r.b]));
  function pixel(r) {
    const [x, y] = project(issue, r.lat, r.lon);
    return [w / 2 + x * scale, h / 2 + y * scale];
  }
  for (const [id, key] of [
    ["before", "a"],
    ["after", "b"],
  ]) {
    const canvas = el(id),
      k = canvas.getContext("2d");
    k.drawImage(base, 0, 0);
    function circle(x, y, size, color, stroke, line = 1) {
      k.beginPath();
      k.arc(x, y, size, 0, 2 * Math.PI);
      k.lineWidth = line;
      if (color) {
        k.fillStyle = color;
        k.fill();
      }
      k.strokeStyle = stroke;
      k.stroke();
    }
    k.setLineDash([4, 6]);
    circle(w / 2, h / 2, 150 * scale, null, "#fff9");
    k.setLineDash([]);
    k.font = "600 15px -apple-system, sans-serif";
    k.textAlign = "left";
    k.fillStyle = "#0a252acc";
    k.fillRect(12, h - 48, 78, 36);
    k.fillRect(12, 12, 34, 30);
    k.fillStyle = "white";
    k.fillRect(25, h - 22, 50 * scale, 2);
    k.fillText("50 km", 25, h - 28);
    k.fillText("N↑", 19, 32);
    for (const [i, r] of rows.entries()) {
      const [x, y] = pixel(r),
        size = 19 * Math.sqrt(r[key] / peak);
      circle(x, y, size, "#ffa255f0", "#3b1e12", 1.4);
      circle(x, y, 1.5, "white", "#203538", 0.7);
      if (i === selected) {
        circle(x, y, Math.max(size + 4, 8), null, "#142f36", 4);
        circle(x, y, Math.max(size + 4, 8), null, "white", 2);
      }
      if (el("reveal").checked && r.observed) {
        circle(x + 7, y - 9, 11, "#074830", "#9bffb0", 2);
        k.textAlign = "center";
        k.fillStyle = "white";
        k.fillText(r.observed, x + 7, y - 4);
      }
    }
    k.beginPath();
    k.moveTo(252, 171);
    k.lineTo(268, 171);
    k.moveTo(260, 163);
    k.lineTo(260, 179);
    k.lineWidth = 5;
    k.strokeStyle = "#0a252a";
    k.stroke();
    k.lineWidth = 2;
    k.strokeStyle = "white";
    k.stroke();
    canvas.onclick = (e) => {
      const x = (e.offsetX * w) / canvas.clientWidth,
        y = (e.offsetY * h) / canvas.clientHeight;
      let min = 30,
        pick = -1;
      rows.forEach((r, i) => {
        const [u, v] = pixel(r),
          d = Math.hypot(x - u, y - v);
        if (d < min) {
          min = d;
          pick = i;
        }
      });
      if (pick >= 0) focusCell(pick);
    };
  }
}
function table(id, keys, rows) {
  el(id).innerHTML =
    "<thead><tr>" +
    keys.map((k) => "<th>" + k + "</th>").join("") +
    "</tr></thead><tbody>" +
    rows
      .map(
        (r) =>
          `<tr class="${r[0] === "Placement" ? "focus" : ""}">${r.map((c) => "<td>" + c + "</td>").join("")}</tr>`,
      )
      .join("") +
    "</tbody>";
}
function evidence() {
  const phase = el("era").value,
    h = el("h").value,
    row = data[phase][h][mode],
    m = row.methods,
    seq = m.sequence,
    chosen = m.makoto;
  label(
    "census",
    num(row.issues) +
      " issues · " +
      num(row.events) +
      " reported M5+ events · " +
      num(row.cells) +
      " cell forecasts · " +
      (mode === "revised" ? "revised catalog" : "simulated delays"),
  );
  const step = (name, estimate, start, ridge, cart) => [
    name,
    ...[start, ridge, cart].map((x) => signed(m[estimate].gain - m[x].gain)),
  ];
  table(
    "steps",
    ["Step", "vs its starting forecast", "vs matched ridge", "vs matched CART"],
    [
      step(
        "Sequence",
        "sequence",
        "halfMakoto",
        "sequence-half-ridge",
        "sequence-half-cart",
      ),
      step("Placement", "makoto", "sequence", "ridge", "cart"),
    ],
  );
  const sub = row.subsets;
  function splitText(k) {
    const item = sub[k];
    return (
      signed(item.gain / item.events) + " (" + num(item.events) + " reports)"
    );
  }
  label(
    "groups",
    "Placement versus sequence in active areas averaged " +
      splitText("active") +
      ", versus " +
      splitText("quiet") +
      " elsewhere. Here active means a previous M5+ within 100 km in 30 days. This is a retrospective breakdown.",
  );
  const names = {
    Soon: "Soon",
    halfMakoto: "Activity",
    adaptiveRegional: "Regional",
    "sequence-half-ridge": "Sequence ridge",
    "sequence-half-cart": "Sequence CART",
    sequence: "Sequence",
    ridge: "Placement ridge",
    cart: "Placement CART",
    makoto: "Placement",
    isotropic: "Without direction",
    noSmall: "Without M3",
    rotated: "Rotated axis",
  };
  table(
    "methods",
    ["Forecast", "Gain over Soon", "Placement minus row", "95% paired range"],
    Object.keys(names).map((k) => {
      const d = m[k];
      return [
        names[k],
        signed(d.gain),
        k === "makoto" ? "—" : signed(d.change),
        k === "makoto" ? "—" : d.region.map((x) => signed(x, 5)).join(" to "),
      ];
    }),
  );
  label(
    "brier",
    "Placement expected " +
      num(Math.round(chosen.expectedOccupied)) +
      " occupied cells across issues. The catalog recorded " +
      num(row.occupied) +
      ". Mean Brier loss per million forecasts moved from " +
      seq.brier.toFixed(3) +
      " to " +
      chosen.brier.toFixed(3) +
      ". Lower is better.",
  );
  label(
    "calibration",
    "Each dot is a probability band. Orange shows placement, teal shows sequence. Above the diagonal the observed frequency exceeded the estimate. Both axes use log scales. Empty bands and bands with zero recorded events appear only in the table.",
  );
  const x = (a) => 80 + 318 * (1 + Math.log10(a) / 8),
    y = (a) => 204 - 190 * (1 + Math.log10(a) / 8);
  let svg = '<g fill="#34565b">';
  for (const power of [0, -2, -4, -6, -8]) {
    const v = 10 ** power,
      t = power === 0 ? "100%" : (v * 100).toFixed(-power - 2) + "%";
    svg += `<path d="M80 ${y(v)}H398M${x(v)} 14V204" stroke="#cad6d2"/><text x="${x(v)}" y="221" text-anchor="middle">${t}</text><text x="76" y="${y(v) + 3}" text-anchor="end">${t}</text>`;
  }
  svg +=
    '<path d="M80 204L398 14" stroke="#49706c" stroke-dasharray="5 3"/><text x="238" y="237" text-anchor="middle">Mean chance</text><text x="80" y="10">Observed</text></g>';
  const bands = [],
    cuts = [
      "0",
      "0.0001%",
      "0.001%",
      "0.01%",
      "0.1%",
      "1%",
      "5%",
      "10%",
      "25%",
      "50%",
      "100%",
    ];
  for (const [j, a] of [seq, chosen].entries()) {
    a.bands.forEach(([n, expected, obs], i) => {
      const k = j ? "Placement" : "Sequence";
      bands.push([
        k,
        cuts[i] + " – " + cuts[i + 1],
        num(n),
        n ? pct(expected / n) : "—",
        num(obs),
        n ? pct(obs / n) : "—",
      ]);
      if (n && obs)
        svg += `<circle cx="${x(expected / n)}" cy="${y(obs / n)}" r="${j ? 3.3 : 6}" fill="${j ? "#ec712e" : "#08675c"}" stroke="#faf8ef"><title>${k} · ${pct(expected / n)} expected, ${pct(obs / n)} observed</title></circle>`;
    });
  }
  el("plot").innerHTML = svg;
  table(
    "bands",
    ["Model", "Band", "Cells", "Mean chance", "Occupied", "Frequency"],
    bands,
  );
  const decision = data.verdict.details[h][mode];
  label(
    "decision",
    (decision.passed ? "Passed" : "Did not pass") +
      " the combined " +
      h +
      "-day test for these reporting assumptions. " +
      (data.verdict.promote
        ? "All tests passed."
        : "The study found no consistent improvement across horizons. The existing live model is unchanged.") +
      " Reporting delays apply to added features. The upstream Soon forecast is fixed.",
  );
}
on("era", "change", evidence);
on("h", "change", evidence);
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
era();
