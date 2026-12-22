import { convertLabToLch, convertLchToLab, convertRgbToLab, parseHex } from "culori/fn"

const dokedu = { name: "Dokedu", light: "#f9f9f9", dark: "#111111", accent: "#0090ff", contrast: 50 }
const seeds = [
  dokedu,
  { name: "Iris", light: "#e4def7", dark: "#242133", accent: "#8366e8" },
  { name: "Ocean", light: "#d8e8f4", dark: "#172531", accent: "#358bd4" },
  { name: "Pine", light: "#d6e8df", dark: "#172b25", accent: "#279875" },
  { name: "Sand", light: "#efe1c9", dark: "#30281e", accent: "#d59029" },
  { name: "Rose", light: "#f7e0e5", dark: "#321e28", accent: "#d85479" },
  { name: "Graphite", light: "#eeeeee", dark: "#191919", accent: "#626976" },
]

export type ThemeColors = { background: string; accent: string; contrast: number }
export type ThemePair = Record<"light" | "dark", ThemeColors>

function presets(mode: "light" | "dark") {
  return seeds.map((seed) => ({ name: seed.name, background: seed[mode], accent: seed.accent, contrast: 50 }))
}
export const themePresets = { light: presets("light"), dark: presets("dark") }
export const defaultTheme = { light: themePresets.light[0]!, dark: themePresets.dark[0]! }

function luminance(hex: string) {
  const [r = 0, g = 0, b = 0] = [1, 3, 5].map((i) => {
    const x = parseInt(hex.slice(i, i + 2), 16) / 255
    return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

type Tone = { l: number; c: number; h?: number }
const clamp = (x: number, max = 100) => Math.min(max, Math.max(0, x))
const round = (x: number) => Number(x.toFixed(3))
function css({ l, c, h }: Tone) {
  return `lch(${round(clamp(l))}% ${round(clamp(c, 132))} ${round(h ?? 0)})`
}
function read(hex: string) {
  return convertLabToLch(convertRgbToLab(parseHex(hex)!))
}

// Each surface starts with a new base in CIE LCH (D50). Keep room for the
// tint when a pale surface would otherwise hit white, or a dark one black.
function shift(base: Tone, delta: number, chroma = 0): Tone {
  const room = delta > 0 ? 100 - base.l : base.l
  const limit = base.c > 0 ? room * 0.45 : room
  return {
    l: base.l + Math.sign(delta) * Math.min(limit, Math.abs(delta)),
    c: base.c ? Math.max(0, base.c + chroma) : 0,
    h: base.h,
  }
}

function selection(base: Tone, accent: Tone) {
  const amount = Math.min(0.35, (1 + base.c / 30) * (base.l > 50 ? 0.18 : 0.05))
  const a = convertLchToLab(base)
  const b = convertLchToLab(accent)
  return convertLabToLch({
    l: a.l + (b.l - a.l) * amount,
    a: a.a + (b.a - a.a) * amount,
    b: a.b + (b.b - a.b) * amount,
  })
}

function surfaceDepth(contrast: number) {
  return (contrast - 0.75 * Math.max(0, contrast - 30)) / 30
}

function palette(base: Tone, accent: string, contrast: number) {
  const dark = base.l <= 50
  // Past 30, surface separation grows slowly while borders grow faster.
  const extra = Math.max(0, contrast - 30)
  const depth = surfaceDepth(contrast)
  const strength = (contrast + 0.4 * extra) * (dark ? 0.08 : -0.09)
  const edge = (amount: number) =>
    css({ ...base, l: base.l + strength * amount, c: base.c ? base.c + strength * (dark ? 0.5 : 1) : 0 })
  const faint = edge(dark ? 2 : 1)
  const border = edge(dark ? 4 : 3.5)
  const solid = edge(5)
  const strong = edge(dark ? 7 : 9)

  const distance = ((3 + (100 - contrast) / 70) / 4) * (0.5 + Math.abs(base.l - 50) / 100)
  // Pull the foreground toward black or white on mid-tone surfaces.
  const legibility = clamp(Math.abs(base.l - 50) / 30, 1)
  const ink = (amount: number, neutral = false) =>
    css({
      l: dark ? 100 - amount * distance * legibility : amount * distance * legibility,
      c: neutral || !base.c ? 0 : (base.c / 2 + 1) * legibility,
      h: base.h,
    })
  const text = ink(dark ? 0 : 10, true)
  const subtle = ink(40)
  const weak = ink(66)
  const shade = (amount: number) => css(shift(base, (dark ? 1 : -1) * amount * depth, dark ? 0.5 * depth : 0))
  const layer = css(shift(base, (dark ? 2 : 1) * depth, dark ? 0.5 * depth : 0))
  const raised = css(shift(base, (dark ? 4.125 : 8) * depth, dark ? 0.5 * depth : 0))
  const overlay = (amount: number) =>
    `color-mix(in srgb, ${dark ? "white" : "black"} ${round(amount * depth)}%, transparent)`
  const mix = (color: string, amount: number, under = css(base)) => `color-mix(in lab, ${color} ${amount}%, ${under})`
  const accentTone = read(accent)
  const accentText = css({ ...accentTone, l: dark ? 78 : 35, c: Math.min(accentTone.c, 70) })
  const onAccent = luminance(accent) > 0.179 ? "black" : "white"
  const focus = css({ ...accentTone, l: dark ? 72 : 48 })
  return {
    "color-scheme": dark ? "dark" : "light",
    "--background-color-layer-0": css(base),
    "--background-color-layer-1": layer,
    "--background-color-layer-2": raised,
    "--background-color-layer-3": css(shift(base, 8 * depth, dark ? 0.5 * depth : 0)),
    "--background-color-tint-subtle": overlay(dark ? 3 : 2),
    "--background-color-tint": overlay(dark ? 5 : 3.5),
    "--background-color-tint-strong": overlay(dark ? 9 : 7),
    "--background-color-tint-subtle-solid": shade(2),
    "--background-color-tint-solid": shade(dark ? 4.25 : 3.5),
    "--background-color-tint-strong-solid": shade(dark ? 6 : 5.5),
    "--text-color-neutral-strong": text,
    "--text-color-neutral": text,
    "--text-color-neutral-subtle": subtle,
    "--text-color-neutral-weak": weak,
    "--border-color-neutral-subtle": faint,
    "--border-color-neutral": border,
    "--border-color-neutral-strong": solid,
    "--divide-color-neutral-subtle": faint,
    "--divide-color-neutral": border,
    "--ring-color-neutral-subtle": border,
    "--ring-color-neutral": solid,
    "--ring-color-neutral-strong": strong,
    "--ring-color-focus": focus,
    "--ring-color-focus-subtle": mix(accent, 24, "transparent"),
    "--shadow-ring-color": border,
    "--shadow-ring-strong-color": solid,
    "--background-color-neutral-subtle": border,
    "--background-color-neutral": solid,
    "--background-color-neutral-strong": strong,
    "--background-color-primary": text,
    "--text-color-on-primary": css(base),
    "--background-color-accent": accent,
    "--background-color-accent-strong": mix(onAccent === "white" ? "black" : "white", 9, accent),
    "--background-color-accent-subtle": css(selection(base, accentTone)),
    "--background-color-accent-subtle-hover": mix(accent, 20),
    "--background-color-accent-subtle-active": mix(accent, 26),
    "--text-color-accent": accentText,
    "--text-color-accent-strong": mix(text, 50, accentText),
    "--text-color-on-accent": onAccent,
    "--border-color-accent": mix(accent, 40),
    "--border-color-accent-strong": mix(accent, 62),
    "--ring-color-accent-subtle": mix(accent, 35),
    "--ring-color-accent": mix(accent, 60),
    "--ring-color-accent-strong": accent,
  }
}

function valid(colors: ThemeColors) {
  return (
    colors &&
    [colors.background, colors.accent].every((c) => typeof c === "string" && /^#[a-f0-9]{6}$/i.test(c)) &&
    Number.isFinite(colors.contrast)
  )
}
export function themeTokens(colors: ThemeColors) {
  if (!valid(colors)) return {}
  return {
    ...palette(read(colors.background), colors.accent, clamp(colors.contrast)),
    "--background-color-layer-0": colors.background,
  }
}

// CSS nesting keeps teleported menus in the active theme. Only emit overrides
// for values that change relative to the parent surface.
export function themeStyles(colors: ThemeColors) {
  if (!valid(colors)) return ""
  const root = themeTokens(colors)
  const base = read(colors.background)
  const contrast = clamp(colors.contrast)
  const depth = surfaceDepth(contrast)
  const dark = base.l <= 50
  const sidebar = shift(base, (dark ? -3.25 : -3.5) * depth)
  const menu = shift(base, 8 * depth, dark ? 0.5 * depth : 0)
  const declarations = (tokens: Record<string, string>, parent: Record<string, string> = {}) =>
    Object.entries(tokens)
      .filter(([k, v]) => v !== parent[k])
      .map(([k, v]) => `${k}:${v};`)
      .join("")
  function surface(selector: string, tone: Tone) {
    const tokens = palette(tone, colors.accent, contrast)
    return `& :where(${selector}){${declarations(tokens, root)}background-color:var(--background-color-layer-0);${rows(tone, tokens)}}`
  }
  function rows(tone: Tone, parent: Record<string, string>) {
    const selected = selection(tone, read(colors.accent))
    const tokens = palette(selected, colors.accent, contrast)
    return `& :where([data-slot="table-row"][data-selected],[role="option"][data-state="checked"],[data-theme-sidebar] [aria-current="page"]){${declarations(tokens, parent)}background-color:var(--background-color-layer-0);&:hover,&[data-highlighted]{background-color:var(--background-color-tint-solid);}}`
  }
  return (
    declarations(root) +
    rows(base, root) +
    surface("[data-theme-sidebar]", sidebar) +
    surface(".material-lg,.material-xl", menu)
  )
}
