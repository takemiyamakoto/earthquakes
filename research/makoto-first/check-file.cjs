const { chromium } = require(process.env.PLAYWRIGHT_MODULE || "playwright");
const path = require("node:path");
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
      if (r.url() !== url) errors.push(r.url());
    });
    await page.goto(url);
    assert.match(await page.innerText("#where"), /49330/);
    await page.tap("#example [data-value=best]");
    assert.match(await page.innerText("#observed"), /^19 /);
    await page.tap("#report [data-value=delayed]");
    await page.tap("#days [data-value='7']");
    await page.selectOption("#model", "state");
    await page.selectOption("#control", "Soon");
    assert.match(await page.innerText("#n"), /20,761/);
    assert.match(await page.innerText("#swing"), /matched ridge leads/);
    await page.selectOption("#omit", "9");
    assert.match(await page.innerText("#swing"), /Makoto stays ahead/);
    await page.tap("#period [data-value=extension]");
    await page.tap("#span [data-value='30']");
    assert.match(await page.innerText("#actual"), /1,305/);
    await page.tap("#calibration summary");
    assert.equal(await page.locator("#bands tr").count(), 10);
    assert.deepEqual(errors, []);
    console.log(
      "Offline Chrome touch navigation passed with no external requests.",
    );
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
