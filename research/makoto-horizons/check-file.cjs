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
    assert.match(await page.innerText("#gain"), /0\.007707/);
    await page.tap('#days [data-value="7"]');
    await page.selectOption("#study", "scale");
    await page.tap("#extra summary");
    assert.match(await page.innerText("#increments"), /0\.001940/);
    await page.tap("#scenario [data-value=delayed]");
    assert.match(await page.innerText("#increments"), /0\.001927/);
    await page.selectOption("#scene", "worst");
    await page.tap('#reduced [data-index="48"]');
    assert.equal(
      await page
        .locator("#complete [aria-pressed=true]")
        .getAttribute("data-index"),
      "48",
    );
    await page.selectOption("#period", "extension");
    assert.match(await page.innerText("#sample"), /1,949/);
    assert(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
    );
    assert.deepEqual(errors, []);
    console.log("Offline touch checks passed with no external requests.");
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
