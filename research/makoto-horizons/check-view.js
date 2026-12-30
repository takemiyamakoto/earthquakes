async (page) => {
  const errors = [];
  const assert = (v, n) => {
    if (!v) throw Error(n);
  };
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("request", (r) => {
    if (!r.url().startsWith("http://127.0.0.1:")) errors.push(r.url());
  });
  await page.setViewportSize({ width: 1280, height: 1040 });
  await page.reload();
  assert((await page.locator("#bars button").count()) === 13, "years");
  assert((await page.innerText("#won")).startsWith("12"), "annual wins");
  await page.screenshot({ path: "output/playwright/desktop.png" });
  const focus = () => page.locator("#bars button[aria-pressed=true]");
  await focus().press("End");
  assert((await page.innerText("#annual")).includes("2026"), "extension");
  await focus().press("Home");
  assert((await page.innerText("#annual")).includes("2014"), "first year");
  let runs = 0;
  for (const s of ["delayed", "revised"]) {
    await page.click('#scenario [data-value="' + s + '"]');
    for (const h of ["7", "30"]) {
      await page.click('#days [data-value="' + h + '"]');
      for (const study of ["scale", "first"]) {
        await page.selectOption("#study", study);
        for (const ref of [
          "Soon",
          "ridge",
          "cart",
          "earlierRidge",
          "earlierCART",
          ...(study === "scale" ? ["noDaily"] : []),
        ]) {
          await page.selectOption("#ref", ref);
          assert(
            await page.evaluate(() => {
              const t = document.body.innerText;
              const b = el("bars");
              return (
                !/undefined|NaN|Infinity/.test(t) &&
                b.children.length === 13 &&
                [...b.children].every(
                  (button) =>
                    button.title.includes("nats") &&
                    parseFloat(button.querySelector("i").style.top) >= 0,
                )
              );
            }),
            "annual " + study + s + h + ref,
          );
          runs++;
        }
      }
      for (const sc of ["best", "median", "worst", "january"]) {
        await page.selectOption("#scene", sc);
        assert(
          await page.evaluate(() => {
            for (let i = 0; i <= Number(slider.max); i++) {
              slider.value = i;
              slider.dispatchEvent(new Event("input"));
              if (
                el("complete").children.length !== 99 ||
                el("reduced").children.length !== 99 ||
                !el("rates").innerText.includes(
                  rate(frame().grid[49][offset()]),
                )
              )
                return false;
            }
            return true;
          }),
          "scene " + sc,
        );
        await page.click("#reset");
      }
    }
    for (const p of ["extension", "replay"]) {
      await page.selectOption("#period", p);
      for (const h of ["1", "7", "30"]) {
        await page.click('#span [data-value="' + h + '"]');
        assert(
          await page.evaluate(() => {
            const v =
              study.results[el("period").value][state.scenario][state.span];
            return (
              el("sample").innerText.includes(count(v.events)) &&
              el("models").children.length === 11 &&
              el("bands").children.length === 10 &&
              el("calibration").querySelectorAll("div").length === 10 &&
              !/NaN|Infinity/.test(el("calibration").innerHTML) &&
              el("units").textContent.includes("3.734375") &&
              el("workedRates").textContent.includes(
                state.scenario === "revised" ? "1.1233" : "1.1368",
              ) &&
              el("models")
                .querySelector(".chosen")
                .innerText.includes(signed(v.methods[choice].gain))
            );
          }),
          "panel",
        );
      }
    }
  }
  await page.selectOption("#ref", "Soon");
  await page.locator("#complete [aria-pressed=true]").press("ArrowRight");
  assert(
    (await page
      .locator("#reduced [aria-pressed=true]")
      .getAttribute("data-index")) === "50",
    "map sync",
  );
  await page.locator("#frame").press("ArrowRight");
  assert(!(await page.innerText("#date")).includes("Jan 1"), "slider");
  await page.click("#reset");
  await page
    .locator(".maps")
    .screenshot({ path: "output/playwright/maps.png" });
  await page
    .locator("details")
    .evaluateAll((ds) => ds.forEach((d) => (d.open = true)));
  for (const width of [1280, 960, 740, 570, 390, 320]) {
    await page.setViewportSize({ width, height: 880 });
    await page.evaluate(() => scrollTo(0, 0));
    assert(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      "overflow " + width,
    );
    if (width === 390)
      await page.screenshot({ path: "output/playwright/phone.png" });
  }
  assert(!errors.length, errors.join(" / "));
  return (
    "Verified selection in " +
    runs +
    " historical contrasts, 12 recurrence settings, all local scenes, keyboard and six layouts."
  );
}
