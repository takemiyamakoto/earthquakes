async (page) => {
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("request", (r) => {
    if (!r.url().startsWith("http://127.0.0.1:"))
      errors.push(r.url().slice(0, 50));
  });
  const check = (v, label) => {
    if (!v) throw Error(label);
  };
  const click = (id, value) =>
    page.click("#" + id + (value ? ' [data-id="' + value + '"]' : ""));
  const read = (id) => page.innerText("#" + id);
  const snap = (name) =>
    page.screenshot({ path: "output/playwright/" + name + ".png" });
  await page.setViewportSize({ width: 1260, height: 980 });
  await page.reload();
  check((await read("score")) === "11.4%", "Tokyo snapshot");
  await snap("desktop");
  await click("coords summary");
  await page.fill("#lat", "-89.92");
  await page.fill("#lon", "179.97");
  await page.press("#lon", "Enter");
  check((await read("pos")).includes("S"), "Coordinates");
  await page.click("#map", { position: { x: 120, y: 220 } });
  check(!(await read("pos")).includes("89.920"), "Click to recenter");
  await page.selectOption("#city", "0");
  await click("mode", "replay");
  await page.selectOption("#model", "7");
  check((await read("score")) === "11.4%", "Tokyo weekly");
  await click("scenario", "delayed");
  await click("days", "1");
  await page.press("#time", "End");
  check((await read("step")).includes("355 /"), "End date");
  await page.press("#time", "ArrowLeft");
  check((await read("step")).includes("354 /"), "Arrow");
  await click("days", "30");
  check((await read("step")).includes("11 /"), "Last month");
  await click("reveal");
  check((await read("outcome")).includes("M5+"), "Outcome");
  await click("back");
  check(!(await read("outcome")), "Sealed until reveal");
  await click("mode", "weekly");
  await click("scenario", "revised");
  await click("examples", "best");
  check((await read("outcome")).includes("+0.237220"), "Selected case");
  await page.evaluate(() => window.scrollTo(0, 0));
  await snap("weekly");
  const first = await read("cellReadout");
  await page.selectOption("#cell", { index: 0 });
  await page.click("#other", { position: { x: 163, y: 221 } });
  check((await read("cellReadout")) !== first, "Cell comparison");
  await click("examples", "worst");
  check((await read("outcome")).includes("−0.639571"), "Worst");
  await click("examples", "typical");
  check((await read("outcome")).includes("0.000242"), "Typical");
  await click("scenario", "delayed");
  await click("examples", "best");
  check((await read("outcome")).includes("0.161815"), "Delayed case");
  await click("period", "extension");
  check((await read("sample")).includes("1,949"), "Extension");
  await click("span", "30");
  check((await read("sample")).includes("1,839"), "Monthly");
  const tested = await page.evaluate((fixtures) => {
    let checks = 0;
    for (const p of [
      ...C.cities,
      { lat: 0, lon: 180 },
      { lat: 0, lon: -180 },
      { lat: 90, lon: 0 },
      { lat: -90, lon: 178 },
    ]) {
      for (const days of [1, 7, 30]) {
        const z = query(p, days);
        const prior = fixtures[checks];
        if (
          prior.days !== days ||
          Math.abs(prior.chance - z.p) > 1e-12 ||
          Math.abs(prior.experimentalM3Chance - z.transfer) > 1e-12 ||
          JSON.stringify(prior.cells) !==
            JSON.stringify(z.cells.map((c) => c.id))
        )
          throw Error("Offline point mismatch");
        if (!z.cells.length || !(z.p > 0 && z.p < 1))
          throw Error("Invalid probability");
        const [x, y] = project(p, 33.46, 157.81),
          [a, b] = inverse(p, x, y);
        if (Math.max(Math.abs(33.46 - a), Math.abs(157.81 - b)) > 1e-6)
          throw Error("Projection");
        checks++;
      }
    }
    return checks;
  }, FIXTURE_LIST);
  for (const width of [320, 390, 720, 768, 1024]) {
    await page.setViewportSize({ width, height: 900 });
    for (const v of ["weekly", "replay", "snap"]) {
      await click("mode", v);
      check(
        await page.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
        width + " " + v,
      );
    }
  }
  await page.setViewportSize({ width: 390, height: 925 });
  await page.selectOption("#city", "0");
  await page.locator("#coords").evaluate((d) => (d.open = false));
  await page.evaluate(() => window.scrollTo(0, 0));
  await snap("mobile");
  check(errors.length === 0, JSON.stringify(errors));
  return (
    "Verified selection, keyboard, widths, projections, controls and " +
    tested +
    " spatial cases"
  );
}
