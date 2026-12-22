import { themeTokens, type ThemeColors } from "#/utils/theme-colors"

function rule(mode: "light" | "dark", colors: ThemeColors) {
  const declarations = Object.entries(themeTokens(colors))
    .map(([name, value]) => `${name}:${value}`)
    .join(";")
  return `:root[data-theme="${mode}"]{${declarations}}@media(prefers-color-scheme:${mode}){:root:not([data-theme]){${declarations}}}`
}

// Applies the saved theme to <html> on every page, including the server render, whether or not the app shows a
// theme control
export default defineNuxtPlugin(() => {
  const theme = useTheme()
  const colors = useThemeColors()
  useHead(() => ({
    style: colors.value
      ? [
          {
            key: "dokedu-colors",
            textContent: rule("light", colors.value.light) + rule("dark", colors.value.dark),
          },
        ]
      : [],
  }))
  useHead({ htmlAttrs: { "data-theme": computed(() => (theme.value === "auto" ? undefined : theme.value)) } })
})
