import { spawn } from "node:child_process"
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs"
// Captures Dokedu UI kitchen pages as full-page screenshots in a private headless Chrome, for comparison
// with Strata's kitchen. Never touches the user's browser profile.
//
//   node scripts/parity/dokedu.mjs <out-dir> <light|dark> <slug>...
//   DOKEDU_EVAL='<js>' runs on each page before the capture (open a menu, check a box, ...)
//   DOKEDU_CLICK / DOKEDU_HOVER send real mouse input to a button by its text (see below)
//   DOKEDU_VIEWPORT=1 captures the whole 1280x880 window instead of the article column
//
// Needs the Dokedu kitchen running at DOKEDU_URL (default http://localhost:3000). Writes
// <out-dir>/<slug>-<scheme>.png, cropped to the page's main column so it lines up with Strata's capture.
import { resolve } from "node:path"

const [outDir, scheme, ...slugs] = process.argv.slice(2)
const base = process.env.DOKEDU_URL ?? "http://localhost:3000"
const chrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
mkdirSync(outDir, { recursive: true })
const profile = mkdtempSync(resolve(outDir, "chrome-"))

const proc = spawn(
  chrome,
  [
    "--headless=new",
    "--remote-debugging-port=0",
    `--user-data-dir=${profile}`,
    "--hide-scrollbars",
    "--no-first-run",
    "about:blank",
  ],
  { stdio: "ignore" },
)

try {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
  let target
  for (let i = 0; i < 50 && !target; i++) {
    await sleep(200)
    try {
      const port = Number(readFileSync(`${profile}/DevToolsActivePort`, "utf8").split("\n")[0])
      const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()
      target = list.find((t) => t.type === "page")
    } catch {}
  }
  if (!target) throw new Error("headless Chrome did not start")

  const ws = new WebSocket(target.webSocketDebuggerUrl)
  await new Promise((r) => ws.addEventListener("open", r, { once: true }))
  let nextId = 0
  const pending = new Map()
  ws.addEventListener("message", (event) => {
    const msg = JSON.parse(event.data)
    if (msg.id && pending.has(msg.id)) {
      pending.get(msg.id)(msg)
      pending.delete(msg.id)
    }
  })
  const send = (method, params = {}) =>
    new Promise((resolve, reject) => {
      const id = ++nextId
      pending.set(id, (msg) => (msg.error ? reject(new Error(`${method}: ${msg.error.message}`)) : resolve(msg.result)))
      ws.send(JSON.stringify({ id, method, params }))
    })

  await send("Page.enable")
  await send("Runtime.enable")
  await send("Network.enable")
  // Headless pages don't have focus by default: focus events never fire, so menus opened by DOKEDU_EVAL don't
  // highlight their selected item and focus rings don't show. Emulate a focused page.
  await send("Emulation.setFocusEmulationEnabled", { enabled: true })
  await send("Network.setCookie", { name: "dokedu-theme", value: scheme, url: base })

  for (const slug of slugs) {
    const path = slug === "overview" ? "/" : `/${slug}`
    // A tall viewport: the kitchen scrolls inside its own panel, so the whole page renders in one frame
    await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 880, deviceScaleFactor: 2, mobile: false })
    await send("Page.navigate", { url: base + path })
    await sleep(1500)
    const { result } = await send("Runtime.evaluate", {
      expression: `(() => {
      const main = document.querySelector('main');
      const article = main?.querySelector('article') ?? main;
      return article ? Math.ceil(article.scrollHeight + 200) : 880;
    })()`,
      returnByValue: true,
    })
    const height = process.env.DOKEDU_VIEWPORT ? 880 : Math.min(Math.max(880, result.value), 12000)
    await send("Emulation.setDeviceMetricsOverride", { width: 1280, height, deviceScaleFactor: 2, mobile: false })
    await sleep(600)
    // DOKEDU_EVAL runs a script on the page first, e.g. clicking a trigger to capture an open overlay:
    //   DOKEDU_EVAL='document.querySelector("button[aria-haspopup]").click()'
    if (process.env.DOKEDU_EVAL) {
      await send("Runtime.evaluate", { expression: process.env.DOKEDU_EVAL, awaitPromise: true })
      await sleep(800)
    }
    // Real mouse input, for triggers that ignore synthetic events (reka menus open on a trusted pointerdown):
    //   DOKEDU_CLICK='Options'          clicks the first button or link whose text or aria-label is "Options"
    //   DOKEDU_CLICK='css:main .card'   clicks the first element matching a selector
    //   DOKEDU_BUTTON=right             right-clicks instead (context menus)
    //   DOKEDU_HOVER='design team'      only moves the mouse there (tooltips, hover cards)
    // Separate several targets with "|" to act on them in turn.
    for (const [mode, spec] of [
      ["hover", process.env.DOKEDU_HOVER],
      ["click", process.env.DOKEDU_CLICK],
    ]) {
      if (!spec) continue
      for (const target of spec.split("|")) {
        const { result: point } = await send("Runtime.evaluate", {
          expression: `(() => {
          const t = ${JSON.stringify(target)};
          const el = t.startsWith("css:") ? document.querySelector(t.slice(4))
            : [...document.querySelectorAll("button, a, [role=button], [role=menuitem]")]
                .find((e) => e.textContent.trim() === t || e.getAttribute("aria-label") === t);
          if (!el) return null;
          const r = el.getBoundingClientRect();
          return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
        })()`,
          returnByValue: true,
        })
        if (!point.value) throw new Error(`DOKEDU_${mode.toUpperCase()}: no element for "${target}"`)
        const { x, y } = point.value
        const button = process.env.DOKEDU_BUTTON === "right" ? "right" : "left"
        await send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y })
        if (mode === "click") {
          await send("Input.dispatchMouseEvent", {
            type: "mousePressed",
            x,
            y,
            button,
            buttons: button === "right" ? 2 : 1,
            clickCount: 1,
          })
          await send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button, buttons: 0, clickCount: 1 })
        }
        await sleep(900)
      }
    }
    // Crop to the article column (page header, sections, adjacent links), the part both kitchens share
    const { result: rect } = await send("Runtime.evaluate", {
      expression: `(() => {
      const el = document.querySelector('main article') ?? document.querySelector('main');
      const r = el.getBoundingClientRect();
      return { x: r.left, y: r.top, width: r.width, height: r.height + 24 };
    })()`,
      returnByValue: true,
    })
    // DOKEDU_VIEWPORT=1 captures the whole 1280x880 window instead (frame, overlays, toasts)
    const clip = process.env.DOKEDU_VIEWPORT
      ? { x: 0, y: 0, width: 1280, height: 880, scale: 1 }
      : { ...rect.value, scale: 1 }
    const { data } = await send("Page.captureScreenshot", { format: "png", clip, captureBeyondViewport: true })
    const file = `${outDir}/${slug}-${scheme}.png`
    writeFileSync(file, Buffer.from(data, "base64"))
    console.log(file)
  }

  ws.close()
} finally {
  proc.kill()
  if (proc.exitCode === null && proc.signalCode === null) await new Promise((resolve) => proc.once("exit", resolve))
  rmSync(profile, { recursive: true, force: true })
}
