// Applies the saved theme to <html> on every page, including the server render, whether or not the app shows a
// theme control
export default defineNuxtPlugin(() => {
  const theme = useTheme()
  useHead({ htmlAttrs: { "data-theme": computed(() => (theme.value === "auto" ? undefined : theme.value)) } })
})
