import { convertLabToLch, convertLabToRgb, convertLchToLab, convertRgbToLab, parseHex } from "culori/fn"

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

function luminance({ r, g, b }: { r: number; g: number; b: number }) {
  const linear = (v: number) => {
    const x = clamp(v, 1)
    return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4
  }
  return 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}
function light(tone: Tone) {
  return luminance(convertLabToRgb(convertLchToLab(tone)))
}
// Keep a single text token readable against every layer, allowing a small
// margin for browser gamut mapping and rounding to 8-bit channels.
function readable(ink: Tone, backgrounds: number[], dark: boolean) {
  const worst = dark ? Math.max(...backgrounds) : Math.min(...backgrounds)
  const target = dark ? 100 : 0
  for (let i = 0; i < 20; i++) {
    const t = i / 20
    const candidate = { ...ink, l: ink.l + (target - ink.l) * t, c: ink.c * Math.sqrt(1 - t) }
    const ratio = (light(candidate) + 0.05) / (worst + 0.05)
    if ((dark ? ratio : 1 / ratio) >= 4.65) return css(candidate)
  }
  return css({ l: target, c: 0 })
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
  const limit = base.c > 0 ? room * 0.85 : room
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
  // Preserve state separation even at minimum contrast. Normalize at 50.
  const effective = contrast - 0.75 * Math.max(0, contrast - 30)
  return 0.8 + (0.2 * effective) / 35
}

// Radix step 9 anchors the identity of each status. Derive the quiet fills
// from the theme's surface so they don't bring a white or black panel with them.
const statusSeeds = {
  danger: "#e5484d",
  success: "#30a46c",
  warn: "#ffc53d",
  attention: "#f76b15",
  info: "#0090ff",
  purple: "#8e4ec6",
}
function statusTokens(surface: Tone, backgrounds: number[], dark: boolean, depth: number, direction: number) {
  const result: Record<string, string> = {}
  const base = convertLchToLab(surface)
  for (const [name, hex] of Object.entries(statusSeeds)) {
    const seed = read(hex)
    const pigment = convertLchToLab(seed)
    const tint = (offset: number, weight: number) =>
      convertLabToLch({
        l: clamp(surface.l + direction * offset * depth),
        a: base.a * (1 - weight) + pigment.a * weight,
        b: base.b * (1 - weight) + pigment.b * weight,
      })
    // Amber needs more pigment near white to retain a yellow warning tint.
    const amber = name === "warn"
    const yellow = amber ? clamp((surface.l - 80) / 20, 1) : 0
    const rest = tint(dark ? 6 : 3.5 - yellow, 0.15 + 0.16 * yellow)
    const hover = tint(dark ? 9 : 6, 0.22 + 0.16 * yellow)
    const pressed = tint(dark ? 12 : 8.5, 0.29 + 0.16 * yellow)
    const behind = [...backgrounds, ...[rest, hover, pressed].map(light)]
    const label = (l: number, c: number) => readable({ l, c, h: seed.h }, behind, dark)
    const border = css(tint(16, 0.43))
    const ring = css(tint(23, 0.56))
    const fill = { ...seed, l: amber ? seed.l : Math.min(seed.l, dark ? 42 : 46) }
    const solid = css(fill)
    result[`--background-color-${name}`] = solid
    result[`--background-color-${name}-strong`] = css(shift(fill, -5))
    result[`--background-color-${name}-subtle`] = css(rest)
    result[`--background-color-${name}-subtle-hover`] = css(hover)
    result[`--background-color-${name}-subtle-active`] = css(pressed)
    result[`--text-color-${name}`] = label(dark ? 78 : 45, Math.min(seed.c, 58))
    result[`--text-color-${name}-strong`] = label(dark ? 91 : 24, 32)
    if (name === "danger" || amber) result[`--text-color-${name}-muted`] = label(dark ? 74 : 42, 25)
    result[`--border-color-${name}`] = border
    result[`--border-color-${name}-strong`] = ring
    result[`--ring-color-${name}-subtle`] = border
    result[`--ring-color-${name}`] = ring
    result[`--ring-color-${name}-strong`] = solid
  }
  return result
}

function palette(base: Tone, accent: string, contrast: number) {
  const dark = light(base) < 0.179
  // On midtones, move surfaces away from the foreground to preserve contrast.
  const middle = dark ? base.l > 28 : base.l < 68
  const direction = (dark ? 1 : -1) * (middle ? -1 : 1)
  // Past 30, surface separation grows slowly while borders grow faster.
  const extra = Math.max(0, contrast - 30)
  const depth = surfaceDepth(contrast)
  const strength = (0.55 + (0.45 * (contrast + 0.4 * extra)) / 58) * (dark ? 4.84 : -5.22)
  const edge = (amount: number) =>
    css({ ...base, l: base.l + strength * amount, c: base.c ? base.c + strength * (dark ? 0.5 : 1) : 0 })
  // Match the kit’s light gray steps 4, 6, 7 and 8 at default contrast.
  // A midtone panel already lifts away from the page. Reduce the extra
  // darkening of its edge, fading back to the default near white.
  const softness = dark ? 0 : clamp((82 - base.l) / 22, 1)
  const faint = edge(dark ? 2.48 : 1.14 - 0.72 * softness)
  const border = edge(dark ? 4 : 2.15)
  const solid = edge(dark ? 5.27 : 2.9)
  const strong = edge(dark ? 7.37 : 4.22)

  const distance = ((3 + (100 - contrast) / 70) / 4) * (0.5 + Math.abs(base.l - 50) / 100)
  // Pull the foreground toward black or white on mid-tone surfaces.
  const legibility = clamp(Math.abs(base.l - 50) / 30, 1)
  const ink = (amount: number, neutral = false) => ({
    l: dark ? 100 - amount * distance * legibility : amount * distance * legibility,
    c: neutral || !base.c ? 0 : (base.c / 2 + 1) * legibility,
    h: base.h,
  })
  const shade = (amount: number) => css(shift(base, direction * amount * depth, dark ? 0.5 * depth : 0))
  const surfaces = [
    base,
    ...(middle || dark ? [3.7, 8.17 - 2.27 * softness, 15.27] : [1.04, 3.2, 5]).map((amount) =>
      shift(base, (middle && dark ? -1 : 1) * amount * depth, dark ? 0.5 * depth : 0),
    ),
  ]
  const backgrounds = surfaces.map(light)
  const text = readable(ink(dark ? 6.7 : 13.5, true), backgrounds, dark)
  const subtle = readable(ink(dark ? 30 : 46), backgrounds, dark)
  const weak = css(ink(dark ? 60 : 64))
  const overlay = (amount: number) =>
    `color-mix(in srgb, ${dark ? "white" : "black"} ${round(amount * depth)}%, transparent)`
  const mix = (color: string, amount: number, under = css(base)) => `color-mix(in lab, ${color} ${amount}%, ${under})`
  const accentTone = read(accent)
  const accentText = readable({ ...accentTone, l: dark ? 65 : 42, c: Math.min(accentTone.c, 70) }, backgrounds, dark)
  const onAccent = luminance(parseHex(accent)!) > 0.179 ? "black" : "white"
  const focus = css({ ...accentTone, l: dark ? 72 : 48 })
  return {
    ...statusTokens(surfaces[1]!, backgrounds, dark, depth, direction),
    "color-scheme": dark ? "dark" : "light",
    "--background-color-layer-0": css(base),
    "--background-color-layer-1": css(surfaces[1]!),
    "--background-color-layer-2": css(surfaces[2]!),
    "--background-color-layer-3": css(surfaces[3]!),
    "--background-color-tint-subtle": overlay(dark ? 3 : 2),
    "--background-color-tint": overlay(dark ? 5 : 3.5),
    "--background-color-tint-strong": overlay(dark ? 9 : 7),
    // In dark themes rest between the raised surface and the selected pill.
    "--background-color-tint-subtle-solid": shade(middle || dark ? 11.6 : 3.13),
    "--background-color-tint-solid": shade(middle || dark ? 18.5 : 5.93),
    "--background-color-tint-strong-solid": shade(middle || dark ? 22 : 8.75),
    "--text-color-neutral-strong": text,
    "--text-color-neutral": text,
    "--text-color-neutral-subtle": subtle,
    "--text-color-neutral-weak": weak,
    "--border-color-neutral-subtle": faint,
    "--border-color-neutral": border,
    "--border-color-neutral-strong": solid,
    "--ring-color-neutral-subtle": border,
    "--ring-color-neutral": solid,
    "--ring-color-neutral-strong": strong,
    "--ring-color-focus": focus,
    "--ring-color-focus-subtle": mix(accent, 24, "transparent"),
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
