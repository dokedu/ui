import assert from "node:assert/strict"
import { spawn } from "node:child_process"
import { mkdirSync, readdirSync, writeFileSync, rmSync } from "node:fs"

import { chromium, type Page } from "playwright"
import { PNG } from "pngjs"

import { themePresets, themeTokens } from "../vue/utils/theme-colors.ts"

const url = process.env.THEME_URL ?? "http://127.0.0.1:3917"
const server = process.env.THEME_URL
  ? null
  : spawn(process.execPath, ["playground/.output/server/index.mjs"], {
      env: { ...process.env, HOST: "127.0.0.1", PORT: "3917" },
      stdio: "inherit",
    })
const out = ".data/theme-check"
rmSync(out, { force: true, recursive: true })
mkdirSync(out, { recursive: true })
const failures = new Set<string>()
function check(ok: boolean, label: string) {
  if (!ok) failures.add(label)
}
const report: { page: string; changedPercent: number }[] = []
async function open(page: Page, slug: string) {
  const response = await page.goto(`${url}/${slug === "index" ? "" : slug}`)
  assert.equal(response?.status(), 200, slug)
  await page.locator("main").first().waitFor()
  await page.waitForFunction(
    () =>
      !!document.querySelector("#__nuxt")?.hasAttribute("data-v-app") ||
      !!(document.querySelector("#__nuxt") as any)?.__vue_app__,
  )
  await page.addStyleTag({
    content:
      "*,*::before,*::after{transition:none!important;animation:none!important;caret-color:transparent!important}",
  })
  await page.evaluate(async () => {
    await document.fonts.ready
  })
}

// Compare the same mounted UI with and without the generator. Small intentional
// color differences are review signals; component behavior is tested separately.
async function compare(page: Page, label: string) {
  const sheet = page.locator("style[data-hid=dokedu-colors]")
  await sheet.waitFor({ state: "attached", timeout: 5000 })
  const actual = await page.screenshot()
  await sheet.evaluate((el: HTMLStyleElement) => {
    el.sheet!.disabled = true
  })
  const original = await page.screenshot()
  await sheet.evaluate((el: HTMLStyleElement) => {
    el.sheet!.disabled = false
  })
  const a = PNG.sync.read(actual),
    b = PNG.sync.read(original)
  let count = 0
  for (let i = 0; i < a.data.length; i += 4) {
    for (let j = i; j < i + 3; j++) {
      if (Math.abs(a.data[j]! - b.data[j]!) > 16) {
        count++
        break
      }
    }
  }
  const changedPercent = Number(((100 * count) / (a.width * a.height)).toFixed(3))
  report.push({ page: label, changedPercent })
  // A large shift needs review even when the focused interaction tests pass.
  check(changedPercent <= 1, `${label}: ${changedPercent}% of viewport changed; inspect ${out}`)
  if (count) {
    writeFileSync(`${out}/${label}-generated.png`, actual)
    writeFileSync(`${out}/${label}-original.png`, original)
  }
}

async function softButton(page: Page, scheme: string) {
  const soft = page.locator("main [data-variant=soft]").first()
  const box = await soft.boundingBox()
  assert(box)
  const x = Math.floor(box.x + 6),
    y = Math.floor(box.y + box.height / 2)
  async function pixels() {
    const { data } = PNG.sync.read(await page.screenshot({ clip: { x: x - 12, y, width: 13, height: 1 } }))
    return [Array.from(data.subarray(0, 3)), Array.from(data.subarray(-4, -1))] as const
  }
  const [parent, rest] = await pixels()
  await soft.hover()
  const [, hover] = await pixels()
  await page.mouse.down()
  const [, pressed] = await pixels()
  await page.mouse.up()
  await page.mouse.move(0, 0)
  const states = [parent, rest, hover, pressed]
  for (let i = 1; i < states.length; i++) {
    const delta = Math.max(...states[i]!.map((n, j) => Math.abs(n - states[i - 1]![j]!)))
    check(delta >= 4, `${scheme} soft button: ${JSON.stringify(states)}`)
  }
}

// Compare the painted outline with its panel, including the shadow.
async function midtoneOutline(page: Page) {
  const tokens = themeTokens({ background: "#808589", accent: "#ffd060", contrast: 42 })
  const style = await page.addStyleTag({
    content:
      ":root:root:root{" +
      Object.entries(tokens)
        .map(([k, v]) => k + ":" + v)
        .join(";") +
      "}",
  })
  try {
    const button = page.locator("main [data-variant=outline]").first()
    const box = await button.boundingBox()
    assert(box)
    const { data } = PNG.sync.read(
      await page.screenshot({
        clip: { x: Math.floor(box.x) - 6, y: Math.floor(box.y + box.height / 2), width: 12, height: 1 },
      }),
    )
    const gray = Array.from({ length: 12 }, (_, i) => (data[i * 4]! + data[i * 4 + 1]! + data[i * 4 + 2]!) / 3)
    const outside = gray[0]!,
      inside = gray[11]!,
      edge = Math.min(...gray)
    check(
      outside - edge >= 6 && outside - edge <= 18 && inside - outside >= 3 && inside - outside <= 9,
      `midtone outline: panel ${outside}, edge ${edge}, fill ${inside}`,
    )
  } finally {
    await style.evaluate((el) => el.remove())
  }
}

async function custom(page: Page, scheme: "light" | "dark") {
  const cases = [
    ...themePresets[scheme],
    { background: scheme === "light" ? "#81878d" : "#556677", accent: "#417cff", name: "midtone" },
    ...(scheme === "light" ? [{ background: "#afb8c1", accent: "#ffd060", name: "blue-gray" }] : []),
    { background: scheme === "dark" ? "#050f0d" : "#eff8ff", accent: "#ffd060", name: "custom" },
  ]
  for (const preset of cases)
    for (const contrast of [0, 50, 100]) {
      const label = `${scheme} ${preset.name} ${contrast}`
      const tokens = themeTokens({ ...preset, contrast })
      const issues = await page.evaluate((values) => {
        const root = document.documentElement
        for (const [k, v] of Object.entries(values)) root.style.setProperty(k, String(v))
        const ctx = document.createElement("canvas").getContext("2d")!
        const probe = document.createElement("span")
        document.body.append(probe)
        function rgb(value: string) {
          probe.style.color = value
          ctx.fillStyle = getComputedStyle(probe).color
          ctx.clearRect(0, 0, 1, 1)
          ctx.fillRect(0, 0, 1, 1)
          return Array.from(ctx.getImageData(0, 0, 1, 1).data.slice(0, 3))
        }
        const bg = (name: string) => rgb(`var(--background-color-${name})`)
        const text = (name: string) => rgb(`var(--text-color-${name})`)
        const lum = (v: number[]) =>
          v.reduce(
            (sum, n, i) =>
              sum + [0.2126, 0.7152, 0.0722][i]! * (n <= 10 ? n / 3294.6 : ((n / 255 + 0.055) / 1.055) ** 2.4),
            0,
          )
        const ratio = (a: number[], b: number[]) =>
          (Math.max(lum(a), lum(b)) + 0.05) / (Math.min(lum(a), lum(b)) + 0.05)
        const errors: string[] = []
        for (const layer of ["layer-0", "layer-1", "layer-2", "layer-3"]) {
          if (ratio(text("accent"), bg(layer)) < 4.5) errors.push(`link on ${layer}`)
          if (ratio(text("neutral"), bg(layer)) < 4.5) errors.push(`text on ${layer}`)
          if (ratio(text("neutral-subtle"), bg(layer)) < 4.5) errors.push(`secondary on ${layer}`)
        }
        if (ratio(text("on-accent"), bg("accent")) < 4.5) errors.push("accent label")
        for (const tone of ["danger", "success", "warn", "attention", "info", "purple"]) {
          const soft = ["subtle", "subtle-hover", "subtle-active"].map((state) => bg(tone + "-" + state))
          const surfaces = [...soft, ...[0, 1, 2, 3].map((n) => bg("layer-" + n))]
          for (const label of [tone, tone + "-strong"]) {
            if (surfaces.some((surface) => ratio(text(label), surface) < 4.5)) errors.push(label + " contrast")
          }
          if (ratio(text("on-" + tone), bg(tone)) < 4.5) errors.push(tone + " solid")
          if (ratio(soft[0]!, bg("layer-1")) > 1.55) errors.push(tone + " soft too bright/dark")
          const states = [bg("layer-1"), ...soft]
          if (states.slice(1).some((state, i) => Math.max(...state.map((n, j) => Math.abs(n - states[i]![j]!))) < 4))
            errors.push(tone + " states")
        }
        const colors = ["layer-1", "tint-subtle-solid", "tint-solid", "tint-strong-solid"].map(bg)
        for (const layer of ["layer-0", "layer-2", "layer-3"]) {
          const surface = bg(layer)
          if (Math.max(...colors[1]!.map((v, j) => Math.abs(v - surface[j]!))) < 4) errors.push("soft on " + layer)
        }
        for (let i = 1; i < colors.length; i++) {
          if (Math.max(...colors[i]!.map((v, j) => Math.abs(v - colors[i - 1]![j]!))) < 4)
            errors.push(`soft state ${i}`)
        }
        const edge = rgb("var(--shadow-ring-color)")
        const expected = rgb(
          getComputedStyle(root).colorScheme === "dark" ? "var(--radix-gray-a4)" : "var(--border-color-neutral-subtle)",
        )
        if (edge.join() !== expected.join()) errors.push("material edge")
        probe.style.color = "var(--shadow-ring-color)"
        const material = document.querySelector("main .material-default")!
        if (!getComputedStyle(material).boxShadow.includes(getComputedStyle(probe).color)) errors.push("control shadow")
        const aside = document.querySelector("aside")!
        if (
          getComputedStyle(aside).backgroundColor !== "rgba(0, 0, 0, 0)" &&
          getComputedStyle(aside).backgroundColor !==
            getComputedStyle(document.querySelector("header")!).backgroundColor
        )
          errors.push("sidebar background")
        for (const el of document.querySelectorAll(
          "aside,main,.material-default,.material-lg,.material-xl,[aria-current=page],[role=option]",
        )) {
          const style = getComputedStyle(el)
          for (const key of Object.keys(values).filter((k) => k.startsWith("--"))) {
            if (style.getPropertyValue(key) !== getComputedStyle(root).getPropertyValue(key))
              errors.push(`scoped ${key}`)
          }
        }
        probe.remove()
        for (const key of Object.keys(values)) root.style.removeProperty(key)
        return [...new Set(errors)]
      }, tokens)
      if (issues.length) failures.add(`${label}: ${issues.join(", ")}`)
    }
}

async function run() {
  if (server) {
    for (let attempt = 0; attempt < 60; attempt++) {
      if (server.exitCode !== null) throw new Error("Kitchen failed to start")
      if (
        await fetch(url).then(
          (r) => r.ok,
          () => false,
        )
      )
        break
      await new Promise((resolve) => setTimeout(resolve, 200))
    }
  }
  const browser = await chromium.launch({ executablePath: process.env.CHROME_PATH })
  try {
    for (const scheme of ["dark", "light"] as const) {
      const page = await browser.newPage({
        colorScheme: scheme,
        reducedMotion: "reduce",
        viewport: { width: 1280, height: 880 },
      })
      const routes =
        process.env.THEME_ROUTES?.split(",") ??
        readdirSync("playground/app/pages")
          .filter((f) => f.endsWith(".vue"))
          .map((f) => f.slice(0, -4))
      for (const slug of routes) {
        await open(page, slug)
        const name = `${scheme}-${slug}`
        if (process.env.DEBUG_THEME) console.log(name)
        await compare(page, name)
        if (slug === "button") {
          await softButton(page, scheme)
          if (scheme === "light") await midtoneOutline(page)
        }
        if (slug === "input") {
          const field = page.locator("main input:not(:disabled)").first()
          await page.keyboard.press("Tab")
          await field.focus()
          check(
            await field.evaluate(
              (e) =>
                e.matches(":focus-visible") &&
                getComputedStyle(e.closest(".material-default")!).getPropertyValue("--material-halo-width").trim() ===
                  "2px",
            ),
            scheme + " input focus",
          )
          await compare(page, name + "-focus")
        }
        if (slug === "select") {
          const trigger = page.locator("main [role=combobox]").first()
          await trigger.focus()
          await page.keyboard.press("ArrowDown")
          await page.getByRole("listbox").waitFor()
          await compare(page, name + "-open")
          await custom(page, scheme)
          await page.keyboard.press("Escape")
          await page.getByRole("listbox").waitFor({ state: "hidden" })
        }
        if (slug === "dialog") {
          await page.getByRole("button", { name: "Rename team" }).click()
          await page.getByRole("dialog").waitFor()
          await compare(page, name + "-open")
          await page.keyboard.press("Escape")
        }
      }
      await page.close()
    }
  } finally {
    await browser.close()
  }
  report.sort((a, b) => b.changedPercent - a.changedPercent)
  writeFileSync(`${out}/report.json`, JSON.stringify(report, null, 2))
  console.log(
    `${report.length} comparisons. Largest differences (% pixels with channel delta >16):`,
    report.slice(0, 5),
  )
  for (const issue of failures) console.error(issue)
  assert.equal(failures.size, 0, "Theme regressions")
}
try {
  await run()
} finally {
  server?.kill()
}
