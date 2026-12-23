import { convertLabToLch, convertLchToLab, convertRgbToLab, parseHex } from "culori/fn"

const dokedu = { name: "Dokedu", light: "#f9f9f9", dark: "#111111", accent: "#0090ff", contrast: 50 }
const seeds = [
  dokedu,
  { name: "Iris", light: "#e3e0ec", dark: "#24222b", accent: "#8366e8" },
  { name: "Ocean", light: "#dfe7ec", dark: "#1e242a", accent: "#358bd4" },
  { name: "Pine", light: "#dde6e1", dark: "#202926", accent: "#279875" },
  { name: "Sand", light: "#e9e2d6", dark: "#2d2924", accent: "#d59029" },
  { name: "Rose", light: "#eee3e5", dark: "#2b2126", accent: "#d85479" },
  { name: "Graphite", light: "#eeeeee", dark: "#191919", accent: "#626976" },
]

export type ThemeColors = { background: string; accent: string; contrast: number }
export type ThemePair = Record<"light" | "dark", ThemeColors>

function presets(mode: "light" | "dark") {
  return seeds.map((seed) => ({ name: seed.name, background: seed[mode], accent: seed.accent, contrast: 50 }))
}
export const themePresets = { light: presets("light"), dark: presets("dark") }
export const defaultTheme = { light: themePresets.light[0]!, dark: themePresets.dark[0]! }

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

// Each status keeps a fixed hue anchor. Derive the quiet fills
// from the theme's surface so they don't bring a white or black panel with them.
const statusSeeds = {
  danger: "#e5484d",
  success: "#30a46c",
  warn: "#ffc53d",
  attention: "#f76b15",
  info: "#0090ff",
  purple: "#8e4ec6",
}
function statusTokens(surface: Tone, white: boolean, depth: number, direction: number) {
  const result: Record<string, string> = {}
  const base = convertLchToLab(surface)
  const dark = surface.l <= 50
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
    // Follow this surface's foreground choice, keeping some pigment at the extremes.
    const label = (l: number, c: number) => {
      const value = white ? Math.max(l, Math.min(96, surface.l + 37)) : Math.min(l, surface.l - 37)
      return css({ l: value, c: Math.min(c, 2 * Math.min(value, 100 - value) + 12), h: seed.h })
    }
    const border = css(tint(16, 0.43))
    const ring = css(tint(23, 0.56))
    const fill = { ...seed, l: amber ? seed.l : Math.min(seed.l, dark ? 42 : 46) }
    const solid = css(fill)
    result[`--text-color-on-${name}`] = amber ? "#202020" : "white"
    result[`--background-color-${name}`] = solid
    result[`--background-color-${name}-strong`] = css(shift(fill, -5))
    result[`--background-color-${name}-subtle`] = css(rest)
    result[`--background-color-${name}-subtle-hover`] = css(hover)
    result[`--background-color-${name}-subtle-active`] = css(pressed)
    result[`--text-color-${name}`] = label(white ? 78 : 45, Math.min(seed.c, 58))
    result[`--text-color-${name}-strong`] = label(white ? 91 : 24, 32)
    if (name === "danger" || amber) result[`--text-color-${name}-muted`] = label(white ? 74 : 42, 25)
    result[`--border-color-${name}`] = border
    result[`--border-color-${name}-strong`] = ring
    result[`--ring-color-${name}-subtle`] = border
    result[`--ring-color-${name}`] = ring
    result[`--ring-color-${name}-strong`] = solid
  }
  return result
}

// The four named fills stay stable across nesting. A surface changes the
// palette for its contents, not the meaning of the next surface's layer.
function surfaces(base: Tone, contrast: number) {
  const depth = surfaceDepth(contrast)
  const dark = base.l <= 50
  // Apply the full elevation until white is close enough to compress the
  // stack. Reserve space above the panel for controls and selected items.
  const room = 100 - base.l
  const linearDepth = (Math.min(contrast, 30) + Math.max(contrast - 30, 0) / 4) / 30
  const panel = Math.min(8 * Math.max(0.45, linearDepth), room * 0.62 * depth)
  const control = Math.min(panel + depth * 2.29, room * 0.79)
  // The neutral default already sits within three L* of white. Its
  // controls can reach pure white without clipping any tint.
  const neutral = !base.c && room < 3
  const offsets = dark
    ? [3.7 * depth, 8.17 * depth, 15.27 * depth]
    : neutral
      ? [1.04 * depth, 3.2 * depth, 5 * depth]
      : [panel, control, control + depth * 3.8]
  return [base, ...offsets.map((offset) => shift(base, offset, dark ? 0.5 * depth : 0))]
}

// Linear uses separate thresholds for surface direction and foreground ink.
function whiteInk(tone: Tone) {
  return tone.l - 0.075 * tone.c <= 65
}

function palette(base: Tone, accent: string, contrast: number) {
  const dark = base.l <= 50
  const white = whiteInk(base)
  const direction = dark ? 1 : -1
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
  const faintStep = dark ? 2.48 : 1.45 + 0.12 * softness
  const faint = edge(faintStep)
  // Convert the target edge's L* change to a fraction of the distance
  // to white or black. A translucent ring keeps the underlying surface hue.
  const room = dark ? 100 - base.l : base.l
  const rimStep = dark ? 1.9 : 1.15 * 1.09
  const rim = (step: number) => {
    const alpha = clamp((Math.abs(strength) * step) / room, 1)
    return `color-mix(in srgb, ${dark ? "white" : "black"} ${round(100 * alpha)}%, transparent)`
  }
  const border = edge(dark ? 4 : 2.15)
  const solid = edge(dark ? 5.27 : 2.9)
  const strong = edge(dark ? 7.37 : 4.22)

  const distance = ((3 + (100 - contrast) / 70) / 4) * (0.5 + Math.abs(base.l - 50) / 100)
  const label = (offset: number, neutral = false) =>
    css({
      l: (white ? 100 : 0) + (dark ? -1 : 1) * offset * distance,
      c: neutral || !base.c ? 0 : base.c / 2 + 1,
      h: base.h,
    })
  // Ease toward Dokedu's softer grays near the dark neutral preset.
  const neutralDark = dark ? clamp((30 - base.l) / 16, 1) * clamp(1 - base.c / 6, 1) : 0
  const text = label(dark ? 6.7 * neutralDark : 10, true)
  const subtle = label(40 - 10 * neutralDark)
  const weak = label(66 - 6 * neutralDark)
  // Move through the surface's LCH hue instead of compositing gray over
  // a tinted fill. A small chroma lift keeps dark highlights from washing out.
  const shade = (amount: number) => css(shift(base, direction * amount * depth, dark && base.c ? 0.5 * depth : 0))
  const overlay = (amount: number) =>
    `color-mix(in srgb, ${dark ? "white" : "black"} ${round(amount * depth)}%, transparent)`
  const inverse = (amount: number) => `rgb(${dark ? "0 0 0" : "255 255 255"} / ${round(amount * depth)}%)`
  const mix = (color: string, amount: number, under = css(base)) => `color-mix(in lab, ${color} ${amount}%, ${under})`
  const accentTone = read(accent)
  const accentText = css({
    ...accentTone,
    l: white ? Math.max(77, base.l + 30) : Math.min(42, base.l - 30),
    c: Math.min(accentTone.c, 70),
  })
  const onAccent = whiteInk(accentTone) ? "white" : "black"
  const focus = css({ ...accentTone, l: dark ? 72 : 48 })
  return {
    ...statusTokens(base, white, depth, direction),
    "color-scheme": dark ? "dark" : "light",
    "--shadow-layer-color": dark ? "rgb(0 0 0 / 30%)" : "rgb(0 0 0 / 4%)",
    "--shadow-ring-color": rim(rimStep),
    "--shadow-ring-thin-color": rim(dark ? 3 : 2.25 * 1.09),
    "--shadow-ring-strong-color": solid,
    "--divide-color-neutral-subtle": faint,
    "--divide-color-neutral": border,
    "--background-color-overlay": "rgb(0 0 0 / 40%)",
    "--background-color-tint-inverse-subtle": inverse(5),
    "--background-color-tint-inverse": inverse(10),
    "--background-color-tint-inverse-strong": inverse(15),
    "--background-color-surface-hover": shade(dark ? 4.25 : 3.5),
    "--background-color-surface-pressed": shade(dark ? 8 : 5.25),
    "--background-color-tint-subtle": overlay(dark ? 3 : 2),
    "--background-color-tint": overlay(dark ? 5 : 3.5),
    "--background-color-tint-strong": overlay(dark ? 9 : 7),
    "--background-color-tint-subtle-solid": shade(dark ? 4.47 : 4.17),
    "--background-color-tint-solid": shade(dark ? 8.3 : 6.97),
    "--background-color-tint-strong-solid": shade(dark ? 11.57 : 9.79),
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
export function themeLayers(colors: ThemeColors): Record<string, string>[] {
  if (!valid(colors)) return []
  const contrast = clamp(colors.contrast)
  const tones = surfaces(read(colors.background), contrast)
  const fills = Object.fromEntries(
    tones.map((tone, i) => [`--background-color-layer-${i}`, i ? css(tone) : colors.background]),
  )
  return tones.map((tone) => ({
    ...fills,
    "--ring-offset-color-layer-1": fills["--background-color-layer-1"]!,
    ...palette(tone, colors.accent, contrast),
  }))
}

export function themeTokens(colors: ThemeColors) {
  return themeLayers(colors)[0] ?? {}
}

// Bind only to explicit surface utilities, including materials rendered in a portal.
// A nested layer 0 must reset every value changed by its parent.
const scopes = [
  ".bg-layer-0",
  ".bg-layer-1",
  '.bg-layer-2,.material-border,.material-default,.material-lg,.material-xl,[data-selected-layer="2"][data-selected],[data-outline-layer="2"]:has(>[data-variant="outline"])',
  '.bg-layer-3,[data-selected-layer="3"]:is([data-state="active"],[data-state="on"])',
]

// Nuxt serializes these rules for SSR and live edits. Plain Vue builds the
// same rules into its Tailwind stylesheet for the two default themes.
export function themeRules(colors: ThemeColors) {
  const layers = themeLayers(colors)
  const root = layers[0]
  if (!root) return []
  // A custom theme may be applied over the standalone defaults. Reset all
  // surface-dependent values, even if they coincide across this theme's layers.
  const local = Object.keys(root).filter((key) => !key.startsWith("--background-color-layer-"))
  return [
    { selector: ":root", values: root },
    ...layers.map((layer, i) => ({
      selector: `:root :where(${scopes[i]})`,
      values: Object.fromEntries(local.map((key) => [key, layer[key]!])),
    })),
  ]
}

export function themeStyles(colors: ThemeColors) {
  return themeRules(colors)
    .map(({ selector, values }) => {
      const css = Object.entries(values)
        .map(([k, v]) => `${k}:${v};`)
        .join("")
      return selector === ":root" ? css : `${selector.replace(":root", "&")}{${css}}`
    })
    .join("")
}
