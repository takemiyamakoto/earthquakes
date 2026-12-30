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
    assert.equal(await page.locator("#period option").count(), 3);
    await page.tap("#earlier [data-value=delayed]");
    await page.tap("#omit");
    assert.match(await page.innerText("#leader"), /Deep ahead/);
    await page.tap("#bars button:last-child");
    assert.equal(await page.locator("#days span").count(), 5);
    await page.tap("#july");
    assert.match(await page.innerText("#days"), /Jul 17/);
    await page.tap('#horizon [data-value="30"]');
    assert.match(await page.innerText("#denominator"), /20,550/);
    await page.tap('#horizon [data-value="1"]');
    await page.selectOption("#period", "extension");
    assert.match(await page.innerText("#denominator"), /1,971/);
    assert.equal(await page.locator("#transferRows tr").count(), 4);
    assert.equal(await page.locator("#bands tr").count(), 10);
    await page.tap("#scenario [data-value=revised]");
    assert.match(await page.innerText("#test"), /part of one year/);
    await page.selectOption("#scene", "worst");
    assert.match(await page.innerText("#explanation"), /fixed spatial/);
    await page.tap('#baseGrid [data-i="40"]');
    assert.equal(
      await page.locator("#mixGrid [aria-pressed=true]").getAttribute("data-i"),
      "40",
    );
    await page.selectOption("#scene", "best");
    await page.tap('#mixGrid [data-i="48"]');
    assert.equal(
      await page
        .locator("#baseGrid [aria-pressed=true]")
        .getAttribute("data-i"),
      "48",
    );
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
