import { themeTokens } from "#/utils/theme-colors"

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
              ":root{" +
              Object.entries(themeTokens(colors.value))
                .map(([k, v]) => k + ":" + v)
                .join(";") +
              "}",
          },
        ]
      : [],
  }))
  useHead({ htmlAttrs: { "data-theme": computed(() => (theme.value === "auto" ? undefined : theme.value)) } })
})
