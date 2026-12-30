const { chromium } = require(process.env.PLAYWRIGHT_MODULE || "playwright")
const { pathToFileURL } = require("node:url")
const assert = require("node:assert/strict")
const { resolve } = require("node:path")
async function run() {
  const browser = await chromium.launch({ channel: "chrome", headless: true })
  const root = resolve(process.argv[2] || "research/showcase")
  try {
    const context = await browser.newContext({
      offline: true,
      hasTouch: true,
      reducedMotion: "reduce",
      viewport: { width: 390, height: 844 },
    })
    const page = await context.newPage()
    const errors = [],
      remote = []
    page.on("pageerror", (e) => errors.push(e.message))
    page.on("request", (request) => {
      if (!request.url().startsWith("file:") && !request.url().startsWith("data:"))
        remote.push(request.url())
    })
    await page.goto(pathToFileURL(root + "/replay/index.html").href)
    await page.locator("#before[aria-label*=cell]").waitFor({ timeout: 45000 })
    await page.evaluate(() => document.fonts.ready.then(() => true))
    assert(
      await page.evaluate(() =>
        Array.from(document.fonts).some((f) => f.family === "Sora" && f.status === "loaded"),
      ),
    )
    await page.locator("[data-model=candidate]").tap()
    const focus = await page.locator("#cell").innerText()
    await page.locator("#after").tap({ position: { x: 95, y: 82 } })
    assert.notEqual(await page.locator("#cell").innerText(), focus)
    await page.locator("#center").tap()
    assert.equal(await page.locator("#cell").innerText(), focus)
    await page.locator('[data-days="7"]').tap()
    assert((await page.locator("#bandTitle").innerText()).startsWith("7-"))
    await page.locator('[data-days="1"]').tap()
    await page.locator("#results details summary").first().tap()
    assert.equal(await page.locator("#subgroups tbody tr").count(), 7)
    await page.locator("#results details summary").last().tap()
    await page.locator("#calibrate details summary").tap()
    assert.equal(await page.locator("#bands tbody tr").count(), 20)
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
    await page.locator("footer a[href*=viewer]").tap()
    await page.locator("#steps button").filter({ hasText: "10°" }).tap()
    assert((await page.locator("body").innerText()).includes("0.059"))
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
    await page.setViewportSize({ width: 1140, height: 870 })
    await page.goto(pathToFileURL(root + "/results/forecast.svg").href)
    if (process.env.ATLAS_SCREENSHOT) await page.screenshot({ path: process.env.ATLAS_SCREENSHOT })
    assert.deepEqual(errors, [])
    assert.deepEqual(remote, [])
    console.log(
      "Offline file check passed for both views, touch, reduced motion, local font, calibration bands, controls, chart and tidal boundary. No external requests.",
    )
  } finally {
    await browser.close()
  }
}
run().catch((e) => {
  console.error(e)
  process.exitCode = 1
})
