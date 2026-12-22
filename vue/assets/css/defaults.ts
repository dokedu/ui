import plugin from "tailwindcss/plugin"

import { defaultTheme, themeRules } from "../../utils/theme-colors"

export default plugin(({ addBase }) => {
  for (const mode of ["light", "dark"] as const) {
    const rules = Object.fromEntries(themeRules(defaultTheme[mode]).map(({ selector, values }) => [selector, values]))
    addBase({ [`@media (prefers-color-scheme: ${mode})`]: rules })
  }
})
