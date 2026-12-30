const { chromium } = require(process.env.PLAYWRIGHT_MODULE || "playwright");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");
(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage({
      viewport: { width: 1240, height: 940 },
      offline: true,
    });
    const url = pathToFileURL(process.argv[2]).href;
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.on("request", (r) => {
      if (r.url() !== url) errors.push(r.url().slice(0, 50));
    });
    await page.goto(url, { timeout: 120000 });
    await page.click("#mode [data-id=weekly]");
    await page.click("#coords summary");
    await page.fill("#lat", "-17.75");
    await page.fill("#lon", "179.9");
    await page.press("#lon", "Enter");
    await page.waitForFunction(() => city === 24);
    await page.click("#scenario [data-id=delayed]");
    await page.press("#time", "End");
    assert.ok((await page.innerText("#pos")).includes("179.900"));
    assert.match(await page.innerText("#step"), /50 \/ 50/);
    await page.click("#reveal");
    assert.match(await page.innerText("#outcome"), /mapped cells/);
    await page.click("#examples [data-id=worst]");
    assert.match(await page.innerText("#outcome"), /−0.643466/);
    await page.click("#mode [data-id=replay]");
    assert.equal(await page.inputValue("#city"), "7");
    const result = await page.evaluate(async () => {
      let means = 0,
        cells = 0,
        terms = 0,
        peak = 0;
      function near(x, y) {
        let e = Math.abs(x - y);
        if (!(e <= 1e-7 * Math.max(0.01, Math.abs(y)))) throw Error([x, y]);
        peak = Math.max(e, peak);
      }
      for (let j = 0; j < 24; j++) {
        const p = C.cities[j],
          z = await assemble(p);
        if (
          z.cells.map((c) => c.id).join() !== M.cells[j].map((c) => c.id).join()
        )
          throw Error("Centers");
        for (let i = 0; i < 50; i++) {
          if (
            z.observed[i].join() !== M.counts[i][j].join() ||
            z.counts[i] !== W.counts[i][j]
          )
            throw Error("Outcomes");
          for (const mode of ["revised", "delayed"]) {
            const a = z[mode][i];
            a.means.forEach((v, k) => {
              near(v, W[mode][i][j][k]);
              means++;
            });
            a.map.forEach((pair, k) =>
              pair.forEach((v, b) => {
                near(v, M[mode][i][j][k][b]);
                cells++;
              }),
            );
            a.terms.forEach((v, k) => {
              near(v, W.terms[mode][i][j][k]);
              terms++;
            });
          }
        }
      }
      return { means, terms, cells, peak };
    });
    assert.equal(result.means, 21600);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify(result));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
