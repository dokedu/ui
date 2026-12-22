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

function palette(base: string, accent: string, contrast: number, dark: boolean) {
  const factor = 0.55 + contrast * 0.009

  const shade = (offset: number) =>
    `oklch(from ${base} calc(clamp(${dark ? "0.15, l, 0.27" : "0.86, l, 0.9821"}) + ${offset * factor}) min(c, 0.068) h)`
  const ink = (lightness: number, chroma: number) =>
    `oklch(from ${base} ${dark ? 1 - lightness : lightness} calc(min(c,0.068) * ${chroma}) h)`
  const text = ink((dark ? 0.101 : 0.2935) - contrast * 0.001, 0)
  const subtle = ink((dark ? 0.28 : 0.553) - contrast * 0.001, 0.5)
  const weak = ink((dark ? 0.502 : 0.683) - contrast * 0.0008, 0.38)
  const layer = shade(dark ? 0.0358 : 0.009)
  const raised = shade(dark ? 0.0744 : 0.018)
  const mix = (color: string, amount: number, under = layer) => `color-mix(in oklch, ${color} ${amount}%, ${under})`
  const edge = (amount: number) => mix(text, amount * factor, raised)
  const overlay = (amount: number) => mix(text, amount * factor, "transparent")
  const accentText = `oklch(from ${accent} ${dark ? 0.84 : 0.36} min(c,0.15) h)`
  const onAccent = luminance(accent) > 0.179 ? "black" : "white"
  const focus = `oklch(from ${accent} ${dark ? 0.76 : 0.51} c h)`
  return {
    "--background-color-layer-0": shade(0),
    "--background-color-layer-1": layer,
    "--background-color-layer-2": raised,
    "--background-color-layer-3": shade(dark ? 0.1356 : 0.05),
    "--background-color-tint-subtle": overlay(dark ? 3.5 : 2.35),
    "--background-color-tint": overlay(dark ? 7 : 5.9),
    "--background-color-tint-strong": overlay(dark ? 10.6 : 9),
    "--background-color-tint-subtle-solid": edge(dark ? 0 : 6),
    "--background-color-tint-solid": edge(dark ? 4.75 : 9.1),
    "--background-color-tint-strong-solid": edge(dark ? 5 : 9.1),
    "--text-color-neutral-strong": text,
    "--text-color-neutral": text,
    "--text-color-neutral-subtle": subtle,
    "--text-color-neutral-weak": weak,
    "--border-color-neutral-subtle": edge(dark ? 4.75 : 9.1),
    "--border-color-neutral": edge(dark ? 13.85 : 15.2),
    "--border-color-neutral-strong": edge(dark ? 21.5 : 19.7),
    "--divide-color-neutral-subtle": edge(dark ? 4.75 : 9.1),
    "--divide-color-neutral": edge(dark ? 13.85 : 15.2),
    "--ring-color-neutral-subtle": edge(dark ? 13.85 : 15.2),
    "--ring-color-neutral": edge(dark ? 21.5 : 19.7),
    "--ring-color-neutral-strong": edge(dark ? 34 : 27.5),
    "--ring-color-focus": focus,
    "--ring-color-focus-subtle": mix(accent, 24, "transparent"),
    "--shadow-ring-color": edge(13),
    "--shadow-ring-strong-color": edge(dark ? 21.5 : 19.7),
    "--background-color-neutral-subtle": edge(dark ? 13.85 : 15.2),
    "--background-color-neutral": edge(dark ? 21.5 : 19.7),
    "--background-color-neutral-strong": edge(dark ? 34 : 27.5),
    "--background-color-primary": text,
    "--text-color-on-primary": raised,
    "--background-color-accent": accent,
    "--background-color-accent-strong": mix(onAccent === "white" ? "black" : "white", 9, accent),
    "--background-color-accent-subtle": mix(accent, 14),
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

export function themeTokens(theme: ThemePair) {
  function resolve(colors: ThemeColors, dark: boolean) {
    if (
      !colors ||
      ![colors.background, colors.accent].every((c) => typeof c === "string" && /^#[a-f0-9]{6}$/i.test(c)) ||
      !Number.isFinite(colors.contrast)
    )
      return
    return palette(colors.background, colors.accent, Math.max(0, Math.min(100, colors.contrast)), dark)
  }
  const day = resolve(theme.light, false)
  const night = resolve(theme.dark, true)
  if (!day || !night) return {}
  const names = Object.keys(day) as (keyof typeof day)[]
  return Object.fromEntries(names.map((name) => [name, `light-dark(${day[name]}, ${night[name]})`]))
}
