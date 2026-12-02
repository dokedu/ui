// Light, dark or the system setting. Stored in a cookie rather than localStorage so the server renders the right
// data-theme and theme controls from the start; reading it only on the client made both flash on reload.
// "auto" sets no attribute and the tokens follow the system through light-dark().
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
