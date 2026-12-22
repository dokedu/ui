import { themeStyles, type ThemeColors } from "#/utils/theme-colors"

function rule(mode: "light" | "dark", colors: ThemeColors, auto = false) {
  const block = `:root{${themeStyles(colors)}}`
  return auto ? `@media(prefers-color-scheme:${mode}){${block}}` : block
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
            textContent:
              theme.value === "auto"
                ? rule("light", colors.value.light, true) + rule("dark", colors.value.dark, true)
                : rule(theme.value, colors.value[theme.value]),
          },
        ]
      : [],
  }))
  useHead({ htmlAttrs: { "data-theme": computed(() => (theme.value === "auto" ? undefined : theme.value)) } })
})
