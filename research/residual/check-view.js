async (page) => {
  const errors = [];
  const assert = (ok, msg) => {
    if (!ok) throw Error(msg);
  };
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("request", (r) => {
    if (!/^(http:\/\/127\.0\.0\.1:|data:|file:)/.test(r.url()))
      errors.push(r.url());
  });
  await page.setViewportSize({ width: 1400, height: 990 });
  await page.reload();
  await page.locator("#years button").first().waitFor();
  await page.screenshot({ path: "output/playwright/desktop.png" });
  for (const key of ["replay", "extension", "dev"]) {
    await page.selectOption("#period", key);
    for (const h of ["1", "7", "30"]) {
      await page.click('[data-h="' + h + '"]');
      assert((await page.locator("#bins tr").count()) === 10, "calibration");
      assert((await page.locator("#designs tr").count()) === 18, "controls");
      assert((await page.locator(".compare").count()) === 3, "references");
      assert(
        (await page.locator(".yr").count()) ===
          { replay: 12, extension: 1, dev: 10 }[key],
        "annual slots",
      );
      for (const i of [1, 2, 0]) {
        const element = page.locator('[data-ref="' + i + '"]');
        await element.press("Enter");
        assert(
          (await page.locator("#annual").innerText()).endsWith(
            ["Soon", "Ridge", "CART"][i],
          ),
          "wrong comparison",
        );
        await page.locator(".yr").first().press("Enter");
        const ok = await page.evaluate(() => {
          const y = Object.keys(
            data[document.querySelector("#period").value][days].years,
          )[0];
          return document.querySelector("#readout").innerText.startsWith(y);
        });
        assert(ok, "year comparison");
      }
      assert(
        !/NaN|undefined|Infinity/.test(await page.locator("body").innerText()),
        "missing data",
      );
    }
  }
  await page.selectOption("#period", "replay");
  await page.click('[data-h="1"]');
  await page.click("#reliability summary");
  await page.click("#steps summary");
  for (const [kind, date] of [
    ["loss", "2015-09-16"],
    ["trace", "2025-07-30"],
    ["gain", "2021-02-10"],
  ]) {
    await page.click('[data-case="' + kind + '"]');
    assert(
      (await page.locator("#date").innerText()).startsWith(date),
      "wrong day",
    );
    assert((await page.locator("g.tile").count()) === 198, "wrong grid");
  }
  const verified = await page.evaluate(() => {
    for (const s of data.scenes) {
      sample.value = s.date.slice(0, 4);
      mode.value = s.mode;
      illustrate();
      if (!document.getElementById("date").textContent.startsWith(s.date))
        return false;
      for (const j of [0, 49, 98]) {
        const a = document.querySelector("#soon-map").children[j];
        a.focus({ preventScroll: true });
        if (
          !document
            .getElementById("cellname")
            .textContent.endsWith("Cell " + s.cells[j][0])
        )
          return false;
        if (
          !document
            .querySelector("#deep-map")
            .children[j].classList.contains("selected")
        )
          return false;
        const v = Number(
          document.getElementById("cellrates").rows[2].cells[1].textContent,
        );
        const expected = s.cells[j][6] * Math.exp(s.cells[j][8]);
        if (Math.abs(v / expected - 1) > 0.00051) return false;
      }
    }
    return true;
  });
  assert(verified, "local forecasts");
  await page.click('[data-case="gain"]');
  await page.locator("#soon-map .selected").press("ArrowLeft");
  assert(
    (await page.locator("#deep-map .selected").getAttribute("data-i")) === "48",
    "keyboard",
  );
  await page.locator("#deep-map .selected").press("ArrowRight");
  await page
    .locator("#examples")
    .screenshot({ path: "output/playwright/grid.png" });
  await page.click("#all summary");
  assert((await page.locator("#chains td").count()) > 0, "no rule");
  for (const width of [1200, 760, 390, 320]) {
    await page.setViewportSize({ width, height: 844 });
    await page.evaluate(() => window.scrollTo(0, 0));
    await page.waitForTimeout(150);
    assert(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= window.innerWidth,
      ),
      "overflow " + width,
    );
    if (width === 390 || width === 1200)
      await page.screenshot({
        path: "output/playwright/" + width + ".png",
        fullPage: true,
      });
  }
  assert(!errors.length, errors.join(" / "));
  return "All nine combinations, three references, learned rule, 37 linked grids, calibration, four widths and keyboard navigation verified";
}
