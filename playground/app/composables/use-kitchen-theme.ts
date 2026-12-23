import { defaultTheme, themePresets, themeTokens, type ThemeColors } from "#/utils/theme-colors"

type Mode = "light" | "dark"
type Saved = ThemeColors & { name: string }
type Preferences = {
  choice: string
  system: Record<Mode, string>
  custom: Saved[]
  selected: number
}
const presets = (["light", "dark"] as const).flatMap((mode) =>
  themePresets[mode].map((colors) => {
    const label = mode === "light" ? "Light" : "Dark"
    return {
      mode,
      colors,
      value: `${mode}:${colors.name}`,
      label: colors.name === "Dokedu" ? label : `${colors.name} ${label}`,
    }
  }),
)

function migrate(pair: typeof defaultTheme, mode: Mode | "auto"): Preferences {
  const custom: Saved[] = []
  function key(slot: Mode) {
    const value = pair[slot] ?? defaultTheme[slot]
    const match = presets.find(
      ({ colors }) =>
        colors.background === value.background && colors.accent === value.accent && colors.contrast === value.contrast,
    )
    if (match) return match.value
    custom.push({ ...value, name: `Custom ${custom.length + 1}` })
    return `saved:${custom.length - 1}`
  }
  const system = { light: key("light"), dark: key("dark") }
  const current = mode === "auto" ? "auto" : system[mode]
  return {
    system,
    choice: mode,
    selected: current === "saved:1" ? 1 : 0,
    custom,
  }
}

export function useKitchenTheme() {
  const mode = useTheme()
  const colors = useThemeColors()
  const dark = usePreferredDark()
  const prefs = useCookie<Preferences>("kitchen-appearance", {
    sameSite: "lax",
    maxAge: 31536000,
    default: () => {
      const pair = useCookie<typeof defaultTheme | null>("kitchen-themes").value
      if (pair) return migrate(pair, mode.value)
      const old = useCookie<{ light: string; dark: string; name: string; accent: string; contrast: number } | null>(
        "kitchen-colors",
      ).value
      if (!old?.light || !old.dark) return migrate(defaultTheme, mode.value)
      const { light, dark, ...common } = old
      return migrate({ light: { ...common, background: light }, dark: { ...common, background: dark } }, mode.value)
    },
  })
  const editing = ref(false)
  const custom = computed(() => prefs.value.custom[prefs.value.selected])
  const activeMode = computed(() => (dark.value ? "dark" : "light"))
  function resolve(key: string, slot: Mode) {
    return (
      presets.find((p) => p.value === key)?.colors ??
      prefs.value.custom[Number(key.split(":")[1])] ??
      defaultTheme[slot]
    )
  }
  const pair = computed(() => ({
    light: resolve(prefs.value.system.light, "light"),
    dark: resolve(prefs.value.system.dark, "dark"),
  }))
  function slotFor(key: string): Mode {
    const preset = presets.find((p) => p.value === key)
    if (preset) return preset.mode
    return themeTokens(resolve(key, "light"))["color-scheme"] === "dark" ? "dark" : "light"
  }
  // Older cookies stored a preset or "custom" directly as the interface choice.
  const legacy = prefs.value.choice
  if (legacy !== "auto" && legacy !== "light" && legacy !== "dark") {
    const key = legacy === "custom" ? `saved:${prefs.value.selected}` : legacy
    const slot = slotFor(key)
    prefs.value.system[slot] = key
    prefs.value.choice = slot
  }
  const appearance = computed<Mode | "auto">(() =>
    prefs.value.choice === "dark" ? "dark" : prefs.value.choice === "light" ? "light" : "auto",
  )
  const activeSlot = computed(() => (appearance.value === "auto" ? activeMode.value : appearance.value))
  const current = computed(() => pair.value[activeSlot.value])
  const preview = ref<ThemeColors>()
  const selected = computed(() => (appearance.value === "auto" ? "auto" : prefs.value.system[activeSlot.value]))
  watchEffect(() => {
    // Previewing or editing a theme never changes the assigned appearance.
    if (mode.value !== appearance.value) mode.value = appearance.value
    const sample = preview.value ?? (editing.value ? custom.value : undefined)
    colors.value = sample ? { light: sample, dark: sample } : pair.value
  })
  function switchMode(value: Mode | "auto") {
    editing.value = false
    prefs.value.choice = value
  }
  // Keep the entire SSR preference within the browser cookie size limit.
  const canAdd = computed(() => prefs.value.custom.length < 8)
  function add() {
    if (!canAdd.value) return
    const { background, accent, contrast } = current.value
    let n = 1
    while (prefs.value.custom.some((t) => t.name === `Custom ${n}`)) n++
    prefs.value.custom.push({ name: `Custom ${n}`, background, accent, contrast })
    prefs.value.selected = prefs.value.custom.length - 1
    editing.value = true
  }
  function choose(value: string) {
    if (value === "auto") return switchMode("auto")
    const slot = slotFor(value)
    if (value.startsWith("saved:")) prefs.value.selected = Number(value.slice(6))
    prefs.value.system[slot] = value
    switchMode(slot)
  }
  function remove() {
    if (!prefs.value.custom.length) return
    const index = prefs.value.selected
    for (const slot of ["light", "dark"] as const) {
      const key = prefs.value.system[slot]
      if (!key.startsWith("saved:")) continue
      const id = Number(key.split(":")[1])
      if (id === index) prefs.value.system[slot] = `${slot}:Dokedu`
      else if (id > index) prefs.value.system[slot] = `saved:${id - 1}`
    }
    prefs.value.custom.splice(index, 1)
    prefs.value.selected = Math.max(0, Math.min(index, prefs.value.custom.length - 1))
    editing.value = false
  }
  const customOptions = computed(() =>
    prefs.value.custom.map((colors, i) => ({
      value: `saved:${i}`,
      label: colors.name.trim() || `Custom ${i + 1}`,
      colors,
    })),
  )
  const modes = computed(
    () =>
      [
        { value: "auto", label: "System", colors: pair.value[activeMode.value] },
        { value: "light", label: "Light", colors: pair.value.light },
        { value: "dark", label: "Dark", colors: pair.value.dark },
      ] as const,
  )
  const quickOptions = computed(() => [modes.value[0], ...customOptions.value, ...presets])
  const systemOptions = (slot: Mode) => [...presets.filter((p) => p.mode === slot), ...customOptions.value]
  return {
    preview,
    selected,
    prefs,
    custom,
    editing,
    choose,
    add,
    remove,
    canAdd,
    appearance,
    switchMode,
    modes,
    quickOptions,
    customOptions,
    systemOptions,
  }
}

export const kitchenThemeKey: InjectionKey<ReturnType<typeof useKitchenTheme>> = Symbol("kitchen-theme")
