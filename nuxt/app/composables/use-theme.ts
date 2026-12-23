// SSR and hydration select the same theme. Auto follows the system preference.
export type Theme = "auto" | "light" | "dark"

export function useTheme() {
  const cookie = useCookie<string | null>("dokedu-theme", { maxAge: 60 * 60 * 24 * 365, sameSite: "lax" })
  // Shared state, so every caller sees a change at once
  const theme = useState<Theme>("dokedu-theme", () =>
    cookie.value === "light" || cookie.value === "dark" ? cookie.value : "auto",
  )
  return computed<Theme>({
    get: () => theme.value,
    set: (value) => {
      theme.value = value
      cookie.value = value
    },
  })
}
