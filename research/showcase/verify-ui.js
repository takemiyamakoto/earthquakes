async (page) => {
  const fail = (msg) => {
    throw new Error(msg)
  }
  const errors = []
  page.on("pageerror", (e) => errors.push(e.message))
  page.on("console", (e) => {
    if (e.type() === "error") errors.push(e.text())
  })
  const remote = []
  page.on("request", (r) => {
    if (!/^(http:\/\/127\.0\.0\.1:|data:|file:)/.test(r.url())) remote.push(r.url())
  })
  await page.setViewportSize({ width: 1440, height: 1000 })
  await page.reload()
  await page.locator("#before[aria-label*=cell]").waitFor({ timeout: 45000 })
  await page.evaluate(() => document.fonts.ready.then(() => true))
  if (
    !(await page.evaluate(() =>
      Array.from(document.fonts).some((font) => font.family === "Sora" && font.status === "loaded"),
    ))
  )
    fail("missing local typeface")
  for (const link of await page
    .locator("footer a[href^='../']")
    .evaluateAll((links) => links.map((a) => a.href))) {
    const resp = await page.request.get(link)
    if (!resp.ok()) fail("missing local reference " + link)
  }
  const totals = await page.evaluate(() => {
    const tally = { fallback: 0, explained: 0 }
    for (const [model, days] of Object.entries(ATLAS.samples)) {
      for (const day of days) {
        for (const row of day.cells) {
          if (row[7] === null) {
            if (row[4] !== row[5] || row[6] !== 0 || model !== "candidate")
              throw new Error("invalid fallback")
            tally.fallback++
          } else {
            const trace = explain(day, row, model)
            if (!Number.isFinite(trace.v) || !Number.isFinite(trace.actual))
              throw new Error("nonfinite trace")
            tally.explained++
          }
        }
      }
    }
    return tally
  })
  if (!totals.explained || !totals.fallback) fail("missing coverage")
  const capture = async (path, fullPage = false) =>
    page.screenshot({ path: "output/playwright/" + path + ".png", fullPage, timeout: 45000 })
  await capture("daily")
  await capture("full", true)
  const cell = () => page.locator("#cell").innerText()
  for (const key of ["Outlook", "candidate"]) {
    await page.locator('[data-model="' + key + '"]').click()
    for (const example of ["Loss", "Middle", "Gain"]) {
      await page.locator('[data-pick="' + example + '"]').click()
      if (!(await page.locator('[data-pick="' + example + '"][aria-pressed=true]').count()))
        fail("stale rank")
      const a = await cell()
      await page.locator("#after").press("ArrowRight")
      if (a === (await cell())) fail("no keyboard move")
      await page.locator("#after").press("Escape")
      if (a !== (await cell())) fail("no recenter")
      await page.locator("#before").click({ position: { x: 70, y: 100 } })
      if (a === (await cell())) fail("no pointer move")
      const values = await page
        .locator("canvas")
        .evaluateAll((cs) => cs.map((c) => c.ariaLabel.split("cell ")[1].split(",")[0]))
      if (values[0] !== values[1]) fail("different selected cells")
    }
    await page.locator("#slider").press("Home")
    if (!(await page.locator("#prev").isDisabled())) fail("slider start")
    await page.locator("#slider").press("End")
    if (!(await page.locator("#next").isDisabled())) fail("slider end")
    await page.locator("#prev").click()
    await page.locator("#next").click()
    await page.locator(".observed").click()
    if (!(await page.locator("#outcome").innerText()).includes("hidden")) fail("outcome")
    await page.locator(".observed").click()
    for (const h of [7, 30, 1]) {
      await page.locator('[data-days="' + h + '"]').click()
      if (!(await page.locator("#bandTitle").innerText()).startsWith(h + "-"))
        fail("stale calibration")
      if (
        (await page.locator("#subgroups tbody tr").count()) !== 7 ||
        (await page.locator("#subgroups thead th").count()) !== (h === 1 ? 5 : 4) ||
        (await page.locator("#controls tbody tr").count()) !== 18 ||
        !(await page.locator("#highBand").innerText()).includes("50%")
      )
        fail("stale comparison")
    }
  }
  await page.locator('[data-pick="Gain"]').click()
  if (await page.locator("#rule").isVisible()) {
    await page.locator("#rule summary").click()
    if (!(await page.locator("#direction tbody tr").count())) fail("missing direction")
    if ((await page.locator("#ruleNumber option").count()) > 1) {
      const old = await page.locator("#formula").textContent()
      await page.locator("#ruleNumber").selectOption({ index: 1 })
      if (old === (await page.locator("#formula").textContent()))
        fail("rule selector did not update")
    }
    await page.locator("#rule summary").click()
  }
  await page.evaluate(() => window.scrollTo(0, 0))
  for (const width of [320, 390, 700, 1024, 1440]) {
    await page.setViewportSize({ width, height: 844 })
    if (await page.evaluate(() => document.documentElement.scrollWidth > innerWidth))
      fail("overflow " + width)
    if (width === 390) await capture("phone")
  }
  if (remote.length || errors.length) fail(JSON.stringify({ remote, errors }))
  return (
    "Verified synchronized maps, methods, outcomes, keyboard, dates, five layouts and calibration " +
    JSON.stringify(totals)
  )
}
