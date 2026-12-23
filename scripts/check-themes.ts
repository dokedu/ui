import assert from "node:assert/strict"
import { spawn } from "node:child_process"
import { readFileSync, mkdirSync, readdirSync, writeFileSync, rmSync } from "node:fs"

import { chromium, type Page } from "playwright"
import { PNG } from "pngjs"

import { themePresets, themeLayers, themeStyles } from "../vue/utils/theme-colors.ts"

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
const contrastNotes: Record<string, string[]> = {}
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

const baseline = JSON.parse(readFileSync(new URL("./theme-baseline.json", import.meta.url), "utf8"))
// Compare against the frozen v2.1 sRGB values on the same DOM. Small intentional
// color differences are review signals; component behavior is tested separately.
async function compare(page: Page, label: string) {
  const sheet = page.locator("style[data-hid=dokedu-colors]")
  await sheet.waitFor({ state: "attached", timeout: 5000 })
  const actual = await page.screenshot()
  await sheet.evaluate((el: HTMLStyleElement) => {
    el.sheet!.disabled = true
  })
  const scheme = label.split("-")[0]!
  const reference = await page.addStyleTag({
    content:
      ":root{color-scheme:" +
      scheme +
      ";" +
      Object.entries(baseline[scheme])
        .map(([k, v]) => k + ":" + v)
        .join(";") +
      "}",
  })
  const original = await page.screenshot()
  await reference.evaluate((el) => el.remove())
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
  const colors = { background: "#808589", accent: "#ffd060", contrast: 42 }
  const original = page.locator("style[data-hid=dokedu-colors]")
  await original.evaluate((el: HTMLStyleElement) => {
    el.sheet!.disabled = true
  })
  const style = await page.addStyleTag({ content: ":root:root:root{" + themeStyles(colors) + "}" })
  try {
    const actual = await page
      .locator("main .bg-layer-1")
      .first()
      .evaluate((el) => {
        const s = getComputedStyle(el)
        return ["--background-color-layer-1", "--background-color-layer-2", "--text-color-neutral"].map((k) =>
          parseFloat(s.getPropertyValue(k).split("(")[1]!),
        )
      })
    check(
      actual.every((n, i) => Math.abs(n - [64.01, 66.273, 100][i]!) < 0.01),
      "midtone layer lightness or foreground",
    )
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
    // Same lavender as the live comparison. Read the actual material and
    // panel, so a change to utility bindings also fails the test.
    for (const contrast of [42, 100]) {
      const lavender = { ...colors, background: "#DBD1F2", contrast }
      await style.evaluate((el, css) => {
        el.textContent = ":root:root:root{" + css + "}"
      }, themeStyles(lavender))
      const [panel, control, selection] = await button.evaluate((el) => {
        const material = getComputedStyle(el.querySelector(".material-default")!)
        return [
          getComputedStyle(el.closest(".bg-layer-1")!).backgroundColor,
          material.backgroundColor,
          material.getPropertyValue("--background-color-layer-3"),
        ].map((value) => parseFloat(value.split("(")[1]!))
      })
      check(
        panel! >= 94 && control! >= 96 && control! - panel! > 1.8 && selection! > control!,
        `lavender at ${contrast}: ${panel}, ${control}, ${selection}`,
      )
      if (contrast === 42)
        check(
          Math.abs(panel! - 94.229) < 0.01 && Math.abs(control! - 96.492) < 0.01,
          "lavender elevation at matched contrast",
        )
    }
  } finally {
    await style.evaluate((el) => el.remove())
    await original.evaluate((el: HTMLStyleElement) => {
      el.sheet!.disabled = false
    })
  }
}

async function interactionFills(page: Page, slug: string, scheme: "light" | "dark") {
  const theme = { background: scheme === "light" ? "#eddbf0" : "#321e28", accent: "#ffd060", contrast: 50 }
  const sheet = page.locator("style[data-hid=dokedu-colors]")
  const saved = await sheet.textContent()
  await sheet.evaluate((el, css) => {
    el.textContent = `:root{${css}}`
  }, themeStyles(theme))
  try {
    const controls = slug === "button" ? ["outline", "ghost"] : ["option"]
    for (const kind of controls) {
      const target =
        kind === "option" ? page.getByRole("option").first() : page.locator(`main [data-variant=${kind}]`).first()
      const fill = kind === "option" ? target : target.locator(":scope > span").first()
      const read = () =>
        fill.evaluate((el) => {
          const s = getComputedStyle(el)
          return [s.backgroundColor, s.backgroundImage]
        })
      await target.hover()
      const hover = await read()
      await page.mouse.down()
      const pressed = await read()
      await page.mouse.move(0, 0)
      await page.mouse.up()
      if (scheme === "light") {
        const lightness = (color: string) => parseFloat(color.split("(")[1]!)
        const change = lightness(hover[0]!) - lightness(pressed[0]!)
        check(change >= 1 && change <= 2, `${kind} hover to press: ${change} L*`)
      }
      const layer = kind === "ghost" ? 1 : 2
      const palette = themeLayers(theme)[layer]!
      for (const [state, paint] of [
        ["hover", hover],
        ["pressed", pressed],
      ] as const) {
        const expected = palette[`--background-color-surface-${state}`]!
        const actual = paint[0]!
        const lch = (s: string) => s.match(/[\d.]+/g)?.map(Number) ?? []
        const [, chroma, hue] = lch(palette[`--background-color-layer-${layer}`]!)
        const [, c, h] = lch(actual)
        check(
          actual.startsWith("lch(") &&
            paint[1] === "none" &&
            c! >= chroma! - 0.01 &&
            Math.abs(h! - hue!) < 0.01 &&
            lch(expected).every((n, i) => Math.abs(n - lch(actual)[i]!) < 0.01),
          `${scheme} ${kind} ${state}: ${paint} expected ${expected}`,
        )
      }
    }
  } finally {
    await sheet.evaluate((el, s) => {
      el.textContent = s
    }, saved)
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
      const colors = { ...preset, contrast }
      const layers = themeLayers(colors)
      for (const [index, layer] of layers.entries()) {
        for (const key of Object.keys(baseline[scheme])) check(!!layer[key], `${label}: layer ${index} missing ${key}`)
        check(
          !/--radix-|light-dark\(|var\(/.test(Object.values(layer).join(";")),
          `${label}: layer ${index} depends on external colors`,
        )
      }
      for (const token of ["--shadow-ring-color", "--shadow-ring-thin-color"]) {
        check(new Set(layers.map((l) => l[token])).size > 1, `${label}: fixed opacity for ${token}`)
      }
      const issues = await page.evaluate(
        ({ layers, css }) => {
          const original = document.querySelector<HTMLStyleElement>("style[data-hid=dokedu-colors]")!.sheet!
          original.disabled = true
          const sheet = document.createElement("style")
          sheet.textContent = ":root:root:root{" + css + "}"
          document.head.append(sheet)
          const ctx = document.createElement("canvas").getContext("2d")!
          const probe = document.createElement("span")
          const fixture = document.createElement("div")
          fixture.style.position = "fixed"
          document.body.append(fixture)
          const errors: string[] = []
          const warnings: string[] = []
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
          function scope(el: Element, index: number) {
            const style = getComputedStyle(el)
            for (const [key, value] of Object.entries(layers[index]!)) {
              if (key.startsWith("--") && style.getPropertyValue(key).trim() !== value)
                errors.push(`${el.tagName} layer ${index} ${key}`)
            }
          }
          let parent = fixture
          for (const i of [0, 1, 2, 3, 0]) {
            const surface = document.createElement("div")
            surface.className = `bg-layer-${i}`
            parent.append(surface)
            parent = surface
            surface.append(probe)
            scope(surface, i)
            const base = bg(`layer-${i}`)
            const verify = (name: string, foreground: number[], background = base) => {
              const contrast = ratio(foreground, background)
              if (contrast < 4.5) warnings.push(`${i} ${name} ${contrast.toFixed(2)}`)
              if (contrast < 1.6) errors.push(`${i} ${name} nearly invisible`)
            }
            verify("primary", text("neutral"))
            verify("secondary", text("neutral-subtle"))
            verify("link", text("accent"))
            verify("accent label", text("on-accent"), bg("accent"))
            const states = (name: string, colors: number[][]) => {
              for (let j = 1; j < colors.length; j++)
                if (Math.max(...colors[j]!.map((n, k) => Math.abs(n - colors[j - 1]![k]!))) < 4)
                  errors.push(`layer ${i} ${name} state ${j}`)
            }
            states("soft", [base, ...["tint-subtle-solid", "tint-solid", "tint-strong-solid"].map(bg)])
            for (const tone of ["danger", "success", "warn", "attention", "info", "purple"]) {
              const soft = ["subtle", "subtle-hover", "subtle-active"].map((state) => bg(`${tone}-${state}`))
              for (const name of [tone, tone + "-strong"])
                for (const fill of [base, ...soft]) verify(name, text(name), fill)
              verify(tone + " solid", text("on-" + tone), bg(tone))
              if (ratio(soft[0]!, base) > 1.55) errors.push(tone + " soft too bright/dark")
              states(tone, [base, ...soft])
            }
            const dark = getComputedStyle(surface).colorScheme === "dark"
            const opacity = (key: string) => {
              const edge = rgb(`var(${key})`)
              if (!edge.every((n) => n === (dark ? 255 : 0))) errors.push(`layer ${i} rim polarity`)
              return ctx.getImageData(0, 0, 1, 1).data[3]!
            }
            const normal = opacity("--shadow-ring-color")
            const thin = opacity("--shadow-ring-thin-color")
            if (normal <= 0 || thin <= normal || thin >= 255) errors.push(`layer ${i} rim opacity`)
          }
          const aside = document.querySelector("aside")!
          scope(aside, 0)
          if (
            getComputedStyle(aside).backgroundColor !== "rgba(0, 0, 0, 0)" &&
            getComputedStyle(aside).backgroundColor !==
              getComputedStyle(document.querySelector("header")!).backgroundColor
          )
            errors.push("sidebar background")
          const material = document.querySelector("main .material-default")!
          material.append(probe)
          probe.style.color = matchMedia("(min-resolution: 2dppx)").matches
            ? "var(--shadow-ring-thin-color)"
            : "var(--shadow-ring-color)"
          if (!getComputedStyle(material).boxShadow.includes(getComputedStyle(probe).color))
            errors.push("control shadow")
          for (const el of document.querySelectorAll("main .material-default,[role=listbox],[role=option]"))
            scope(el, 2)
          probe.remove()
          fixture.remove()
          sheet.remove()
          original.disabled = false
          return { errors: [...new Set(errors)], warnings: [...new Set(warnings)] }
        },
        { layers, css: themeStyles(colors) },
      )
      if (issues.errors.length) failures.add(`${label}: ${issues.errors.slice(0, 6).join(", ")}`)
      if (issues.warnings.length) contrastNotes[label] = issues.warnings
    }
}

async function themePicker(page: Page) {
  page.setDefaultTimeout(5000)
  await open(page, "button")
  const trigger = page.getByRole("button", { name: "Switch theme", exact: true })
  const manage = async () => {
    await trigger.click()
    await page.getByRole("menuitem", { name: "Manage themes…" }).click()
    await page.waitForURL("**/colors")
    await page.getByRole("heading", { name: "Colors & themes", level: 1 }).waitFor()
  }
  const combo = (name: string) => page.getByRole("combobox", { name, exact: true })
  async function choose(name: string, value: string) {
    await combo(name).click()
    await page.getByRole("option", { name: value, exact: true }).click()
    await page.waitForFunction(
      ({ name, value }) => {
        const label = Array.from(document.querySelectorAll("label")).find((el) => el.textContent?.trim() === name)
        return label && document.getElementById(label.htmlFor)?.innerText.trim() === value
      },
      { name, value },
    )
  }
  async function background(value: string) {
    await page.waitForFunction(
      (hex) => getComputedStyle(document.documentElement).getPropertyValue("--background-color-layer-0").trim() === hex,
      value,
    )
  }
  await manage()
  const theme = combo("Light theme")
  const fill = () => theme.locator(".material-default").evaluate((el) => getComputedStyle(el).backgroundColor)
  await page.mouse.move(0, 0)
  const rest = await fill()
  await page.getByText("Light theme", { exact: true }).hover()
  assert.equal(await fill(), rest, "Hovering a settings label should not highlight the select")
  await theme.hover()
  assert.notEqual(await fill(), rest)
  const ocean = page.getByRole("option", { name: "Ocean Light", exact: true })
  const prefs = () => page.evaluate(() => document.cookie.split("; ").find((c) => c.startsWith("kitchen-appearance=")))
  {
    await theme.click()
    const saved = await prefs()
    await ocean.hover()
    await background("#dfe7ec")
    assert.equal(await prefs(), saved)
    await page.keyboard.press("ArrowDown")
    await background("#dde6e1")
    await page.keyboard.press("Escape")
    await background("#f9f9f9")
    assert.equal(await prefs(), saved)
  }
  await choose("Light theme", "Sand Light")
  await choose("Dark theme", "Ocean Dark")
  await page.emulateMedia({ colorScheme: "dark" })
  await background("#1e242a")
  await page.emulateMedia({ colorScheme: "light" })
  await background("#e9e2d6")
  await page.getByLabel("New custom theme").click()
  for (const label of ["Accent", "Background"]) {
    const row = page.locator('[data-slot="settings-row"]').filter({ has: page.getByLabel(label + " hex") })
    const field = await row.locator("label.material-default").boundingBox()
    assert(field && field.width > 0 && field.height > 0)
    assert.deepEqual(await row.locator('input[type="color"]').boundingBox(), field, label + " picker anchor")
  }
  await page.getByLabel("Theme name").fill("Evening")
  await page.getByLabel("Background hex").fill("#808589")
  await page.keyboard.press("Tab")
  await background("#808589")
  await page.getByRole("button", { name: "Done", exact: true }).click()
  assert.equal((await combo("Custom themes").innerText()).trim(), "Evening")
  await background("#e9e2d6")
  await choose("Light theme", "Evening")
  await background("#808589")
  await open(page, "button")
  await background("#808589")
  const modeItem = (name: string) => page.getByRole("menuitemcheckbox", { name, exact: true })
  const switchMode = async (name: string) => {
    await trigger.click()
    await modeItem(name).click()
  }
  await trigger.click()
  assert.equal(await page.getByRole("menuitemcheckbox").count(), 3)
  assert.equal(await modeItem("System").getAttribute("aria-checked"), "true")
  const before = await prefs()
  await modeItem("Dark").hover()
  await background("#1e242a")
  await page.keyboard.press("ArrowUp")
  await background("#808589")
  await page.keyboard.press("Escape")
  assert.equal(await prefs(), before)
  await switchMode("Dark")
  await background("#1e242a")
  await open(page, "button")
  await background("#1e242a")
  await switchMode("Light")
  await background("#808589")
  await page.emulateMedia({ colorScheme: "dark" })
  await background("#808589")
  await switchMode("System")
  await background("#1e242a")
  await page.emulateMedia({ colorScheme: "light" })
  await manage()
  await choose("Light theme", "Sand Light")
  await page.getByLabel("New custom theme").click()
  await page.getByLabel("Theme name").fill("Slate")
  assert.equal(await combo("Custom themes").count(), 0)
  await page.getByText("Edit “Slate”", { exact: true }).waitFor()
  await page.getByRole("button", { name: "Done", exact: true }).click()
  await choose("Custom themes", "Evening")
  await page.getByRole("button", { name: "Edit", exact: true }).click()
  assert.equal(await page.getByLabel("Theme name").inputValue(), "Evening")
  await page.getByRole("button", { name: "Done", exact: true }).click()
  await background("#e9e2d6")
  await choose("Dark theme", "Evening")
  await page.emulateMedia({ colorScheme: "dark" })
  await background("#808589")
  await open(page, "button")
  const shortcut = await page.evaluate(() => (/Mac|iPhone|iPad/.test(navigator.platform) ? "Meta+k" : "Control+k"))
  const command = page.locator("[data-command] input")
  await page.keyboard.press(shortcut)
  await command.fill("manage themes")
  await command.press("Enter")
  await page.waitForURL("**/colors")
  await command.waitFor({ state: "hidden" })
  await page.keyboard.press(shortcut)
  await command.fill("theme")
  await command.press("ArrowDown")
  await page.locator("[data-command] [data-highlighted]").getByText("Evening", { exact: true }).waitFor()
  await command.fill("theme ocean")
  await background("#dfe7ec")
  await command.press("ArrowDown")
  await background("#1e242a")
  await command.press("ArrowUp")
  await background("#dfe7ec")
  await command.press("Escape")
  await background("#808589")
  await page.keyboard.press(shortcut)
  await command.fill("theme sand")
  await background("#e9e2d6")
  await command.fill("no-such-theme")
  await background("#808589")
  await command.fill("theme ocean dark")
  await background("#1e242a")
  await command.press("Enter")
  await command.waitFor({ state: "hidden" })
  await open(page, "button")
  await background("#1e242a")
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
    if (!process.env.THEME_ROUTES || process.env.THEME_ROUTES.split(",").includes("button")) {
      const retina = await browser.newPage({ deviceScaleFactor: 2, reducedMotion: "reduce" })
      await open(retina, "button")
      const button = retina.locator("main [data-variant=outline]").first()
      const shadow = await button
        .locator(".material-default")
        .first()
        .evaluate((el) => getComputedStyle(el).boxShadow)
      check(shadow.includes("0px 0px 0px 0.5px"), "Retina material hairline")
      await retina.keyboard.press("Tab")
      await button.focus()
      check(await button.evaluate((el) => getComputedStyle(el).outlineWidth === "2px"), "Retina button focus outline")
      await open(retina, "input")
      const field = retina.locator("main input:not(:disabled)").first()
      await retina.keyboard.press("Tab")
      await field.focus()
      const focused = await field.evaluate((el) => getComputedStyle(el.closest(".material-default")!).boxShadow)
      check(!focused.startsWith("rgba(0, 0, 0, 0)") && focused.includes("0px 0px 0px 1px"), "Retina input focus edge")
      await retina.close()
    }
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
          await interactionFills(page, slug, scheme)
          if (scheme === "light") await midtoneOutline(page)
        }
        if (slug === "segmented") {
          const selected = page
            .locator('main [data-selected-layer="3"]:is([data-state="on"],[data-state="active"])')
            .first()
          await selected.waitFor({ timeout: 4000 })
          const token = await selected.evaluate((el) =>
            getComputedStyle(el).getPropertyValue("--background-color-danger-subtle").trim(),
          )
          check(
            token === themeLayers(themePresets[scheme][0]!)[3]!["--background-color-danger-subtle"],
            name + " selection palette",
          )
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
          await interactionFills(page, slug, scheme)
          await page.keyboard.press("Escape")
          await page.getByRole("listbox").waitFor({ state: "hidden" })
        }
        if (slug === "dialog") {
          await page.getByRole("button", { name: "Rename team" }).click()
          await page.getByRole("dialog").waitFor()
          await compare(page, name + "-open")
          const panel = page.getByRole("dialog")
          const local = await panel.evaluate((el) =>
            [el, el.querySelector("input")!].map((e) =>
              getComputedStyle(e).getPropertyValue("--background-color-danger-subtle").trim(),
            ),
          )
          const expected = themeLayers(themePresets[scheme][0]!)[2]!["--background-color-danger-subtle"]
          check(
            local.every((value) => value === expected),
            name + " dialog and nested field palettes",
          )
          await page.keyboard.press("Escape")
        }
      }
      if (scheme === "light" && routes.includes("button")) await themePicker(page)
      await page.close()
    }
  } finally {
    await browser.close()
  }
  writeFileSync(`${out}/contrast.json`, JSON.stringify(contrastNotes, null, 2))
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
