const { chromium } = require(process.env.PLAYWRIGHT_MODULE || "playwright");
const { pathToFileURL } = require("node:url");
const path = require("node:path"),
  fs = require("node:fs"),
  http = require("node:http"),
  assert = require("node:assert/strict");
const filename = path.join(__dirname, "index.html"),
  html = fs.readFileSync(filename);
const prefix = "/atlas/lab/placement/";
const server = http.createServer((req, res) => {
  if (req.url === prefix)
    res.writeHead(200, { "Content-Type": "text/html;charset=utf-8" }).end(html);
  else res.writeHead(404).end();
});
async function check(browser, width, file) {
  const mobile = width < 600;
  const page = await browser.newPage({
    viewport: { width, height: mobile ? 850 : 1010 },
    isMobile: mobile,
    hasTouch: mobile,
    offline: file,
    reducedMotion: "reduce",
  });
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  const url = file
    ? pathToFileURL(filename).href
    : "http://127.0.0.1:" + server.address().port + prefix;
  page.on("request", (r) => {
    if (!r.url().startsWith("data:") && r.url() !== url)
      errors.push("Request " + r.url().slice(0, 100));
  });
  page.setDefaultTimeout(20000);
  const get = (id) => page.locator("#" + id);
  await page.goto(url);
  assert.deepEqual(errors, []);
  await page.waitForFunction(
    () =>
      document
        .querySelector("#before")
        .getContext("2d")
        .getImageData(180, 180, 1, 1).data[3] === 255,
  );
  assert.equal(
    await page
      .locator('#cases [aria-pressed="true"]')
      .getAttribute("data-case"),
    "24",
  );
  const fit = async () =>
    assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth));
  await fit();
  if (process.env.CAPTURE)
    await page.screenshot({
      path: path.join(process.env.CAPTURE, "replay-" + width + ".png"),
      fullPage: true,
    });
  for (const idx of ["0", "49", "24"]) {
    await page.locator('[data-case="' + idx + '"]').click();
    assert.equal(
      await page
        .locator('#cases [aria-pressed="true"]')
        .getAttribute("data-case"),
      idx,
    );
  }
  const w = +(await get("week").inputValue());
  await get(w ? "prev" : "next").click();
  assert.equal(+(await get("week").inputValue()), w + (w ? -1 : 1));
  await get("week").press("Home");
  assert(await get("prev").isDisabled());
  await get("site").selectOption("0");
  assert.equal(await get("left").textContent(), "0.1457 expected");
  assert.equal(await get("right").textContent(), "0.1458 expected");
  assert.equal(await page.locator("#cell option").count(), 20);
  assert(
    !(await get("explanation").textContent()).includes("This cell recorded"),
  );
  await get("reveal").check();
  assert((await get("explanation").textContent()).includes("exact epicenters"));
  await get("cell").selectOption("1");
  await get("after").click({ position: { x: 100, y: 90 } });
  await get("week").press("End");
  assert(await get("next").isDisabled());
  await get("site").selectOption("23");
  await get("mode").selectOption("delayed");
  await page.locator('[data-area="6520"]').click();
  assert((await get("bars").innerText()).includes("1,816 in"));
  await get("unit").selectOption("places");
  assert((await get("change").textContent()).includes("1,494"));
  await get("area").press("Home");
  await get("area").press("End");
  for (const a of ["replay", "extension"])
    for (const b of ["1", "7", "30"]) {
      await get("era").selectOption(a);
      await get("h").selectOption(b);
      assert.equal(await page.locator("#bands tbody tr").count(), 20);
      assert((await page.locator("#plot circle").count()) > 5);
      assert.equal(await page.locator("#methods tbody tr").count(), 12);
      assert.equal(await page.locator("#steps tbody tr").count(), 2);
    }
  await fit();
  assert(
    !/NaN|undefined|Infinity/.test(await page.locator("body").innerText()),
  );
  assert.deepEqual(errors, []);
  console.log("Verified", width, file ? "offline" : "project path");
  await page.close();
}
(async () => {
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  try {
    const browser = await chromium.launch({
      channel: "chrome",
      headless: true,
    });
    try {
      for (const width of [1260, 390, 320])
        await check(browser, width, width !== 320);
    } finally {
      await browser.close();
    }
  } finally {
    server.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
