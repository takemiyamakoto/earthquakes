// Compute a distinct, unscored snapshot using the public browser engine.
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { FirstWeek } from "../../src/first-week.ts";

const source = new URL("../../public/data/", import.meta.url);
const hashes = {};
function load(name) {
  const bytes = readFileSync(new URL(name, source));
  hashes[name] = createHash("sha256").update(bytes).digest("hex");
  return bytes;
}
export function validate(d) {
  const [since, cut, received, issue] = [
    d.since,
    d.cut,
    d.received,
    d.issue,
  ].map(Date.parse);
  const day = 86400000;
  assert(
    since >= Date.parse("2026-11-15T00:00:00Z") &&
      issue >= Date.parse("2026-12-22T00:00:00Z") &&
      issue < Date.parse("2027-01-01T00:00:00Z"),
  );
  assert(
    since < cut &&
      cut <= received &&
      received < issue &&
      issue % day === 0 &&
      cut - since >= day * 30 &&
      issue - cut <= 6 * 3600000,
    "Incomplete or stale receipt",
  );
  assert(
    d.events.length > 0 &&
      d.events.length < 20000 &&
      d.rows === d.events.length,
  );
  const ids = new Set();
  return d.events.map(([iso, lat, lon, mag, id]) => {
    const t = Date.parse(iso);
    assert(
      t >= since &&
        t < cut &&
        Number.isFinite(lat) &&
        Number.isFinite(lon) &&
        Math.abs(lat) <= 90 &&
        Math.abs(lon) <= 180 &&
        Number.isFinite(mag) &&
        mag >= 3 &&
        mag < 11,
    );
    assert(id && !ids.has(id));
    ids.add(id);
    return { time: t / day, lat, lon, mag };
  });
}
export function grids(receipt, folder) {
  const input = readFileSync(receipt);
  const d = JSON.parse(input);
  const events = validate(d);
  const model = JSON.parse(load("first-week.json"));
  const issue = Date.parse(d.issue) / 86400000;
  const since = Date.parse(d.since) / 86400000;
  assert(
    model.through <= issue && since >= model.cut && since <= model.through,
  );
  const app = new FirstWeek(model, new Uint8Array(load("first-week.bin")));
  const fresh = events.filter((e) => e.mag >= 4);
  const previous = app.later.filter((e) => e.time < since);
  app.tell([...previous, ...fresh]);
  const summary = {
    issue: d.issue,
    cut: d.cut,
    received: d.received,
    receipt: createHash("sha256").update(input).digest("hex"),
    hashes,
    refreshed: fresh.length,
    retained: previous.length,
    days: {},
  };
  for (const h of [1, 7, 30]) {
    app.add(h, new Uint8Array(load("first-week-" + h + ".bin")));
    const { rate } = app.at(issue, h);
    assert(
      rate.length === 130392 && rate.every((x) => x > 0 && Number.isFinite(x)),
    );
    const bytes = Buffer.from(rate.buffer, rate.byteOffset, rate.byteLength);
    assert(new Uint8Array(new Uint16Array([1]).buffer)[0] === 1);
    const record = (summary.days[h] = {
      expected: rate.reduce((s, x) => s + x, 0),
      sha256: createHash("sha256").update(bytes).digest("hex"),
    });
    writeFileSync(resolve(folder, "base-" + h + ".f64"), bytes, { flag: "wx" });
    console.log(h, record.expected);
  }
  writeFileSync(resolve(folder, "base.json"), JSON.stringify(summary) + "\n", {
    flag: "wx",
  });
}
if (resolve(process.argv[1]) === fileURLToPath(import.meta.url))
  grids(process.argv[2], process.argv[3]);
