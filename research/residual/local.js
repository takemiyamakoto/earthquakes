// A separate daily illustration. All figures are calculated from scored rows.
const windows = data.scenes;
const sample = $("sample"),
  mode = $("mode");
const place = (lat, lon) =>
  Math.abs(lat).toFixed(2) +
  "° " +
  (lat < 0 ? "S" : "N") +
  ", " +
  Math.abs(lon).toFixed(2) +
  "° " +
  (lon < 0 ? "W" : "E");
const rate = (v) =>
  v >= 1 ? v.toFixed(3) : Number(v.toPrecision(4)).toString();
const pct = (v) =>
  (v >= 0.01 ? (100 * v).toFixed(2) : Number((100 * v).toPrecision(3))) + "%";
const chance = (mu, q) => -Math.expm1(-q * mu);
const scoreText = (v) =>
  v !== 0 && Math.abs(v) < 1e-5 ? v.toExponential(2) : num(v, 5);
function illustrate() {
  const s = windows.find(
    (d) =>
      d.mode === mode.value &&
      (mode.value === "trace" || d.date.startsWith(sample.value)),
  );
  const q = s.q;
  sample.disabled = mode.value === "trace";
  $("date").textContent = s.date + " UTC";
  $("world").textContent =
    count(s.observed) +
    " M5+ worldwide · " +
    num(s.gain, 3) +
    " total nats vs Soon";
  $("reason").textContent =
    mode.value === "trace"
      ? "The center is the cell with the largest change in expected count from ridge among recently active cells in 2024–25. Its fitted rule is shown below."
      : "The center contributed the most to this day’s score difference in absolute terms. Each year’s three days are chosen by worldwide gain over Soon, including empty cells. Outcomes informed these illustrations.";
  function show(i) {
    const [cell, , lat, lon, live, y, mu, lin, log] = s.cells[i];
    const adj = mu * Math.exp(log),
      base = mu * Math.exp(lin);
    $("cellname").textContent = place(lat, lon) + " · Cell " + cell;
    $("actual").textContent = y + " M5+ recorded";
    $("cellrates").innerHTML = [
      ["Soon", mu],
      ["Ridge", base],
      ["Deep", adj],
    ]
      .map(
        ([name, v]) =>
          "<tr><td>" +
          name +
          "</td><td>" +
          rate(v) +
          "</td><td>" +
          pct(chance(v, q)) +
          "</td></tr>",
      )
      .join("");
    const gain = y * log - (adj - mu),
      inc = y * (log - lin) - (adj - base);
    $("adjustment").textContent =
      (live ? "Recent reports within 100 km" : "Background history") +
      " supplied the inputs. The linear correction changed the expected count by " +
      num(100 * Math.expm1(lin), 1) +
      "%. Makoto’s additional change relative to ridge was " +
      num(100 * Math.expm1(log - lin), 1) +
      "%.";
    $("cellgain").textContent =
      "Cell score for Deep vs Soon " +
      scoreText(gain) +
      " nats · vs ridge " +
      scoreText(inc) +
      " nats.";
    for (const a of document.querySelectorAll(".tile")) {
      const selected = Number(a.dataset.i) === i;
      a.classList.toggle("selected", selected);
      a.setAttribute("tabindex", selected ? 0 : -1);
    }
  }
  for (const k of [0, 1]) {
    const map = $(k ? "deep-map" : "soon-map");
    map.innerHTML = s.cells
      .map(([cell, x, lat, lon, , y, mu, , log], i) => {
        const p = chance(mu * Math.exp(k ? log : 0), q);
        const v = Math.max(0, Math.min(1, (Math.log10(p) + 6) / 6));
        const shade =
          "hsl(" +
          (28 - 22 * v) +
          " " +
          (22 + 65 * v) +
          "% " +
          (9 + 54 * v) +
          "%)";
        const px = 295 + 49 * x,
          py = 26 + 49 * Math.floor(i / 11);
        return (
          '<g class="tile" data-i="' +
          i +
          '" role="button" aria-label="' +
          place(lat, lon) +
          ", " +
          pct(p) +
          ", " +
          y +
          ' recorded" transform="translate(' +
          px +
          " " +
          py +
          ')"><rect x="-24.5" y="-24.5" width="49" height="49" fill="' +
          shade +
          '" />' +
          (y
            ? '<circle r="9" fill="#68f1b7" stroke="#041f22" stroke-width="3"/>'
            : "") +
          "</g>"
        );
      })
      .join("");
    for (const a of map.children) {
      const i = Number(a.dataset.i);
      a.onclick = () => show(i);
      a.onfocus = () => show(i);

      a.onkeydown = (e) => {
        const j =
          i +
          ({ ArrowLeft: -1, ArrowRight: 1, ArrowUp: -11, ArrowDown: 11 }[
            e.key
          ] ?? 0);
        if (j !== i || e.key === " " || e.key === "Enter") {
          e.preventDefault();
          if (j >= 0 && j < 99) map.children[j].focus({ preventScroll: true });
        }
      };
    }
  }
  show(49);
}
sample.oninput = () => {
  if (mode.value !== "trace") illustrate();
};
mode.onchange = illustrate;
for (const btn of document.querySelectorAll("[data-case]")) {
  btn.onclick = () => {
    const k = btn.dataset.case;
    const sorted = windows
      .filter((d) => d.mode === k)
      .sort((a, b) => a.gain - b.gain);
    mode.value = k;
    sample.value = (k === "gain" ? sorted.at(-1) : sorted[0]).date.slice(0, 4);
    illustrate();
  };
}
illustrate();
