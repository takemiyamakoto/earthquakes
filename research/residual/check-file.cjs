// Run against the self-contained file, including when extracted outside this tree.
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || "playwright");
const { pathToFileURL } = require("node:url");
const path = require("node:path");
const assert = require("node:assert/strict");
async function verify() {
  const browser = await chromium.launch({
    channel: process.env.BROWSER_CHANNEL || "chrome",
    headless: true,
  });
  try {
    const target = pathToFileURL(
      path.resolve(process.argv[2] || path.join(__dirname, "index.html")),
    ).href;
    const page = await browser.newPage({
      offline: true,
      viewport: { width: 390, height: 850 },
      hasTouch: true,
      isMobile: true,
      deviceScaleFactor: 1,
    });
    const issues = [];
    page.on("pageerror", (e) => issues.push(e.message));
    page.on("request", (r) => {
      if (r.url() !== target) issues.push(r.url());
    });
    await page.goto(target);
    await page.tap('[data-h="30"]');
    assert.match(await page.innerText("#meta"), /20,550/);
    await page.tap('[data-h="1"]');
    await page.selectOption("#period", "extension");
    assert.match(await page.innerText("#sensitivity"), /trailed CART/);
    await page.tap("#reliability summary");
    assert.equal(await page.locator("#bins tr").count(), 10);
    await page.tap('[data-case="trace"]');
    assert.match(await page.innerText("#actual"), /12 M5\+/);
    await page.tap('#soon-map [data-i="50"]');
    assert.equal(
      await page.locator("#deep-map .selected").getAttribute("data-i"),
      "50",
    );
    await page.tap('#deep-map [data-i="49"]');
    assert.match(await page.innerText("#cellrates"), /9\.180/);
    assert(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
    );
    assert.deepEqual(issues, []);
    console.log("Offline file verified with touch, no external requests.");
  } finally {
    await browser.close();
  }
}
verify().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
