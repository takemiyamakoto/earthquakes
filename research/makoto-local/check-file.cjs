const { chromium } = require(process.env.PLAYWRIGHT_MODULE || "playwright");
const path = require("node:path");
const fs = require("node:fs");
const { pathToFileURL } = require("node:url");
const assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage({
      isMobile: true,
      hasTouch: true,
      viewport: { width: 390, height: 844 },
      offline: true,
    });
    const url = pathToFileURL(path.join(__dirname, "index.html")).href;
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.on("request", (r) => {
      if (r.url() !== url) errors.push(r.url().slice(0, 50));
    });
    await page.clock.setFixedTime(new Date("2027-02-01T00:00:00Z"));
    await page.goto(url);
    assert.match(await page.innerText("#status"), /Expired/);
    const download = async () => {
      const d = page.waitForEvent("download");
      await page.tap("#download");
      return JSON.parse(fs.readFileSync(await (await d).path(), "utf8"));
    };
    const selected = await download();
    assert.equal(selected.location.name, "Tokyo");
    assert.equal(selected.actual, undefined);
    assert.ok(selected.forecast.p > 0.113 && selected.forecast.p < 0.115);
    await page.tap("#mode [data-id=replay]");
    await page.selectOption("#model", "7");
    let data = await download();
    assert.equal(data.forecast["Local Makoto"], 0.11359046);
    assert.equal(data.actual, undefined);
    assert.deepEqual(data.reports, []);
    await page.tap("#mode [data-id=weekly]");
    await page.tap("#examples [data-id=worst]");
    data = await download();
    assert.equal(data.location.name, "Port Vila");
    assert.ok(Math.abs(data.gridScoreGain + 0.63957123105) < 1e-8);
    assert.equal(
      data.cells.length,
      data.cells.filter((c) => c.actual !== undefined).length,
    );
    await page.tap("#reveal");
    data = await download();
    assert.equal(data.actual, undefined);
    assert.equal(data.cells[0].actual, undefined);
    assert.deepEqual(errors, []);
    console.log("Offline touch replay, expired snapshot and exports verified.");
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
