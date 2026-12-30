async (page) => {
  const check = (t, msg) => {
    if (!t) throw Error(msg);
  };
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("request", (r) => {
    if (!/^(http:\/\/127\.0\.0\.1:|file:|data:)/.test(r.url()))
      errors.push(r.url());
  });
  await page.setViewportSize({ width: 1280, height: 985 });
  await page.reload();
  await page.locator("#bars button").first().waitFor();
  check((await page.locator("#bars button").count()) === 51, "week count");
  await page.screenshot({ path: "output/playwright/desktop.png" });
  const selected = () => page.locator("#bars [aria-pressed=true]");
  await selected().press("End");
  check(
    (await page.locator("#days span").count()) === 5,
    "last week truncated",
  );
  await selected().press("ArrowLeft");
  check((await page.locator("#days span").count()) === 7, "full week");
  await page.click("#july");
  check((await page.innerText("#days")).includes("Jul 17"), "week selector");
  await page.click("#earlier [data-value=delayed]");
  await page.check("#omit");
  check(
    (await page.innerText("#leader")).startsWith("Deep ahead"),
    "omitted leader",
  );
  await page.uncheck("#omit");
  check((await page.innerText("#edge")).includes("+0.000382"), "delayed gain");
  await page.click("#earlier [data-value=ordinary]");
  check((await page.innerText("#edge")).includes("+0.000670"), "revised gain");
  const periods = await page
    .locator("#period option")
    .evaluateAll((o) => o.map((x) => x.value));
  await page
    .locator("details")
    .evaluateAll((ds) => ds.forEach((d) => (d.open = true)));
  for (const period of periods) {
    await page.selectOption("#period", period);
    for (const s of ["revised", "delayed"]) {
      await page.click("#scenario [data-value=" + s + "]");
      for (const h of ["1", "7", "30"]) {
        await page.click('#horizon [data-value="' + h + '"]');
        check((await page.locator("#bands tr").count()) === 10, "bands");
        check((await page.locator("#designs tr").count()) === 9, "controls");
        check(
          (await page.locator("#contrasts .comparison").count()) === 4,
          "comparisons",
        );
        check(
          !/undefined|NaN|Infinity/.test(
            await page.locator("body").innerText(),
          ),
          "numeric",
        );
        check(
          await page.evaluate(
            ([period, s, h]) => {
              const v = evidence.periods[period][s][h];
              return (
                document
                  .querySelector("#denominator")
                  .textContent.includes(v.events.toLocaleString("en-US")) &&
                document.querySelector(".comparison .bold").textContent ===
                  num(v.methods.selected.gain) &&
                document.querySelector("#loss tr.chosen td:nth-child(2)")
                  .innerText === v.probabilities.selected.brier.toFixed(4)
              );
            },
            [period, s, h],
          ),
          "displayed scores",
        );
      }
    }
  }
  await page.selectOption("#period", periods[0]);
  await page.click('#horizon [data-value="1"]');
  for (const scenario of ["best", "median", "worst", "july"]) {
    await page.selectOption("#scene", scenario);
    check(
      await page.evaluate(() => {
        const s = scene(),
          index = s.focus;
        if (!$("position").innerText.includes(s.cells[index][0])) return false;
        const inspect = () =>
          $("sceneRates").innerText.includes(
            s.frames[Number(slider.value)].rows[index][6].toFixed(6),
          );
        if (!inspect()) return false;
        for (let j = 0; j < s.frames.length; j++) {
          slider.value = j;
          slider.dispatchEvent(new Event("input"));
          if (
            $("mixGrid").children.length !== 99 ||
            $("baseGrid").children.length !== 99 ||
            !$("observed").innerText.startsWith(
              s.frames[j].rows[index][0] + " ",
            )
          )
            return false;
        }
        return true;
      }),
      "local case " + scenario,
    );
    await page.click("#recenter");
  }
  check((await page.innerText("#position")).includes("81186"), "July cell");
  await page.locator("#mixGrid [aria-pressed=true]").press("ArrowLeft");
  check(
    (await page
      .locator("#baseGrid [aria-pressed=true]")
      .getAttribute("data-i")) === "48",
    "location sync",
  );
  await page.selectOption("#scene", "best");
  await page.locator("#moveDay").press("ArrowRight");
  check((await page.innerText("#sceneDay")).includes("Jan 29"), "slider");
  await page.click("#recenter");
  await page.setViewportSize({ width: 1280, height: 1080 });
  await page
    .locator("#replay")
    .screenshot({ path: "output/playwright/map.png" });
  for (const width of [1280, 920, 760, 570, 390, 320]) {
    await page.setViewportSize({ width, height: 850 });
    await page.evaluate(() => scrollTo(0, 0));
    check(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      "overflow " + width,
    );
    if (width === 390 || width === 1280)
      await page.screenshot({
        path: "output/playwright/test" + width + ".png",
        fullPage: true,
      });
  }
  check(!errors.length, errors.join(" / "));
  return (
    "Verified selection across " +
    periods.length * 6 +
    " combinations, omission, keyboard and six widths."
  );
}
