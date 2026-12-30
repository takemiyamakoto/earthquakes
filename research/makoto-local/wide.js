// Optional worldwide file. Expand only latitude rings touching the chosen disk.
const ringData = JSON.parse($("rings").textContent);
async function unpackRing(r) {
  const bytes = Uint8Array.from(atob(ringData[r]), (x) => x.charCodeAt(0));
  const buffer = await new Response(
    new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip")),
  ).arrayBuffer();
  if (buffer.byteLength !== 4 * S.widths[r] * 35 * 50)
    throw Error("Incomplete weekly data");
  return new DataView(buffer);
}
async function assemble(p) {
  const cells = query(p, 7).cells.map(({ id, lat, lon }) => ({ id, lat, lon }));
  const pieces = [];
  let start = 0;
  for (let r = 0; r < S.widths.length; r++) {
    const w = S.widths[r],
      offset = start;
    start += w;
    const hit = cells.filter((c) => c.id >= offset && c.id < start);
    if (!hit.length) continue;
    const field = await unpackRing(r);
    for (const cell of hit)
      pieces.push((i, k) =>
        field.getFloat32(((35 * i + k) * w + cell.id - offset) * 4, true),
      );
  }
  const output = { cells, observed: [], counts: [], revised: [], delayed: [] };
  for (let i = 0; i < 50; i++) {
    const t = Date.parse(W.dates[i]);
    output.counts.push(
      A.events.filter(
        ([iso, a, b]) =>
          t <= Date.parse(iso) &&
          Date.parse(iso) < t + 7 * day &&
          project(p, a, b)[2] <= 150,
      ).length,
    );
    output.observed.push(pieces.map((f) => f(i, 0)));
    for (const [j, label] of ["revised", "delayed"].entries()) {
      const means = Array(9).fill(0),
        terms = Array(8).fill(0),
        map = [];
      for (const f of pieces) {
        const at = (k) => f(i, 1 + 17 * j + k);
        const base = f(i, 1),
          old = at(2),
          state = at(1);
        const row = [
          base,
          state,
          old,
          at(3) || state,
          at(4) || state,
          at(5) || state,
          at(6) || state,
          at(7) || old,
          at(8) || old,
        ];
        row.forEach((v, k) => (means[k] += v));
        map.push([base, row[5]]);
        for (let k = 0; k < 8; k++) terms[k] += at(9 + k);
      }
      output[label].push({ means, terms, map });
    }
  }
  return output;
}
wideQuery = async (lat, lon) => {
  const id = ++revision;
  const p = { name: "Custom weekly point", lat, lon };
  $("coords").open = true;
  $("busy").textContent = "Reading local grids…";
  try {
    const out = await assemble(p);
    if (id !== revision || mode !== "weekly") return;
    if (!$("worldOption")) {
      const option = new Option(p.name, "24");
      option.id = "worldOption";
      $("city").insertBefore(option, $("city").lastElementChild);
    }
    C.cities[24] = p;
    custom = { ...p, name: "Custom point" };
    M.cells[24] = out.cells;
    for (let i = 0; i < 50; i++) {
      C.horizons[7].counts[i][24] = out.counts[i];
      M.counts[i][24] = out.observed[i];
      for (const label of ["revised", "delayed"]) {
        const r = out[label][i];
        W[label][i][24] = r.means;
        W.terms[label][i][24] = r.terms;
        M[label][i][24] = r.map;
      }
    }
    city = 24;
    render();
    $("busy").textContent = "";
  } catch (e) {
    if (id === revision)
      $("busy").textContent =
        "Weekly data unavailable. Use a recent browser with gzip support. The previous selection remains displayed.";
  }
};
$("coords").querySelector("summary").textContent =
  "Enter coordinates · worldwide";
render();
