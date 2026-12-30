async (page) => {
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("request", (r) => {
    if (!r.url().startsWith("http://127.0.0.1:")) errors.push(r.url());
  });
  const check = (v, label) => {
    if (!v) throw Error(label);
  };
  await page.setViewportSize({ width: 1260, height: 990 });
  await page.reload();
  check((await page.innerText("#observed")).startsWith("12 "), "first case");
  await page.screenshot({ path: "output/playwright/desktop.png" });
  const total = await page.innerText("#monthGain");
  await page.locator("#hypothesis").press("Home");
  check((await page.innerText("#difference")).startsWith("+"), "sign at zero");
  await page.click("#restore");
  check(
    (await page.innerText("#difference")).includes("−2.27297"),
    "initial loss",
  );
  check((await page.innerText("#monthGain")) === total, "no mutation");
  await page.locator("#ridge [aria-pressed=true]").press("ArrowRight");
  check(
    (await page
      .locator("#previous button")
      .nth(50)
      .getAttribute("aria-pressed")) === "true",
    "sync",
  );
  await page.locator("#months [aria-pressed=true]").press("Home");
  check(
    (await page.innerText("#when")).startsWith("Jan 1"),
    "calendar navigation",
  );
  await page.locator("#years [aria-pressed=true]").press("Home");
  check(
    (await page.innerText("#selectedYear")).startsWith("2014"),
    "year navigation",
  );
  const result = await page.evaluate(() => {
    const click = (id, v) =>
      $(id)
        .querySelector('[data-value="' + v + '"]')
        .click();
    const pick = (id, x) => {
      $(id).value = x;
      $(id).dispatchEvent(new Event("change"));
    };
    const ok = (v, l) => {
      if (!v) throw Error(l);
    };
    let scenes = 0,
      contrasts = 0,
      bands = 0;
    for (const mode of ["delayed", "revised"]) {
      click("report", mode);
      ok(
        $("upper").children.length === 2 &&
          $("upper").textContent.includes("24 of 42"),
        "high group",
      );
      for (const [i, r] of record.reversal[mode].rows.entries()) {
        pick("omit", i);
        const v = record.reversal[mode].comparisons.halfRidge;
        const val =
          (v.total - (r.gains.halfMakoto - r.gains.halfRidge)) /
          (1839 - r.events);
        ok(
          $("remaining")
            .querySelector(".chosen")
            .textContent.includes(signed(val)),
          "omission",
        );
      }
      pick("omit", 5);
      ok(
        $("swing").textContent.includes("matched ridge leads"),
        "May reversal",
      );
      ok(
        $("earlierLoss").textContent.includes(
          mode === "revised" ? "4.498" : "1.867",
        ),
        "dynamic correction",
      );
      ok($("trace").textContent.includes("0.1366%"), "first event calculation");
      for (const key of ["worst", "middle", "best"]) {
        click("example", key);
        for (let i = 0; i < 11; i++) {
          $("date").value = i;
          $("date").dispatchEvent(new Event("input"));
          const d = record.scenes[key].frames[i];
          ok(
            $("cell").children.length === 5 &&
              $("cell").textContent.includes(d[mode][49][8].toPrecision(5)),
            "cell",
          );
          ok(
            $("previous").children.length === 99 &&
              $("ridge").children.length === 99,
            "grids",
          );
          ok($("observed").textContent.startsWith(d.n[49] + " "), "events");
          scenes++;
        }
      }
      for (const period of ["extension", "replay"]) {
        click("period", period);
        for (const horizon of ["1", "7", "30"]) {
          click("days", horizon);
          if (period === "replay")
            for (const experiment of ["state", "adaptive"]) {
              pick("model", experiment);
              for (const key of Object.keys(labels).filter(
                (k) => k !== "selected",
              )) {
                pick("control", key);
                const values = Array.from($("ledger").children).map((r) =>
                  Number(r.children[1].textContent.replace("−", "-")),
                );
                const ix = Object.keys(labels).indexOf(key);
                const gain = Number(
                  $("total").textContent.split(" ")[0].replace("−", "-"),
                );
                ok(
                  Math.abs(values.at(-1) - values[ix] - gain) < 1.1e-6,
                  "contrast " + key,
                );
                ok(
                  $("years").children.length === 13 &&
                    !/undefined|NaN|Infinity/.test(
                      $("uncertainty").textContent,
                    ),
                  "distribution",
                );
                contrasts++;
              }
            }
          for (const name of Object.keys(conversions)) {
            pick("conversion", name);
            const d = record.study[period][horizon][mode].methods[name];
            ok(
              $("bands").children.length === 10 &&
                $("plot").children.length === 30,
              "bands",
            );
            ok(
              $("compare")
                .querySelector(".chosen")
                .textContent.includes(d.brier.toFixed(4)),
              "Brier",
            );
            ok(!/undefined|NaN|Infinity/.test($("plot").innerHTML), "plot");
            bands++;
          }
        }
      }
    }
    click("example", "worst");
    $("date").value = 9;
    $("date").dispatchEvent(new Event("input"));
    pick("conversion", selected + "Makoto");
    pick("control", "newRidge");
    return { scenes, contrasts, bands };
  });
  check(
    result.scenes === 66 && result.contrasts === 96 && result.bands === 72,
    "settings",
  );
  await page
    .locator("#scores")
    .screenshot({ path: "output/playwright/scores.png" });
  await page
    .locator("#calibration")
    .screenshot({ path: "output/playwright/calibration.png" });
  await page
    .locator("details")
    .evaluateAll((ds) => ds.forEach((d) => (d.open = true)));
  for (const width of [1366, 940, 720, 640, 430, 390, 320]) {
    await page.setViewportSize({ width, height: 880 });
    await page.evaluate(() => window.scrollTo(0, 0));
    check(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      "overflow " + width,
    );
    if (width === 390)
      await page.screenshot({ path: "output/playwright/phone.png" });
  }
  check(!errors.length, errors.join("/"));
  return "Verified selection " + JSON.stringify(result) + " and seven layouts";
}
