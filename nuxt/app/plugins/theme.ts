import { defaultTheme, themeStyles, type ThemeColors } from "#/utils/theme-colors"

function rule(mode: "light" | "dark", colors: ThemeColors, auto = false) {
  const block = `:root{${themeStyles(colors) || themeStyles(defaultTheme[mode])}}`
  return auto ? `@media(prefers-color-scheme:${mode}){${block}}` : block
}

// Applies the saved theme to <html> on every page, including the server render, whether or not the app shows a
// theme control
export default defineNuxtPlugin(() => {
  const theme = useTheme()
  const colors = useThemeColors()
  useHead(() => {
    const pair = colors.value ?? defaultTheme
    const mode = theme.value
    const textContent =
      mode === "auto" ? rule("light", pair.light, true) + rule("dark", pair.dark, true) : rule(mode, pair[mode])
    return { style: [{ key: "dokedu-colors", textContent }] }
  })
})
