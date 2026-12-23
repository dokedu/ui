import type { ThemeColors } from "#/utils/theme-colors"

// Reka focuses the selected item on open and moves focus on pointer movement.
// Only keyboard navigation should bypass the hover delay.
export function useThemePreview() {
  const { preview } = inject(kitchenThemeKey)!
  const open = ref(false)
  let keyboard = false
  let pending: ThemeColors | undefined
  const { start, stop } = useTimeoutFn(
    () => {
      preview.value = pending
    },
    100,
    { immediate: false },
  )
  function clear() {
    stop()
    keyboard = false
    preview.value = undefined
  }
  watch(
    open,
    (value) => {
      if (!value) clear()
    },
    { flush: "sync" },
  )
  onScopeDispose(() => {
    if (open.value) clear()
  })
  useEventListener(
    "keydown",
    (event) => {
      if (!open.value) return
      if (event.key === "Escape") return clear()
      stop()
      keyboard = true
    },
    { capture: true },
  )
  function hover(event: PointerEvent, colors?: ThemeColors) {
    if (!open.value || event.pointerType === "touch") return
    keyboard = false
    pending = colors
    start()
  }
  function highlight(colors?: ThemeColors) {
    if (open.value && keyboard) preview.value = colors
  }
  function itemEvents(colors?: ThemeColors) {
    return {
      onPointerenter: (event: PointerEvent) => hover(event, colors),
      onPointerleave: (event: PointerEvent) => hover(event),
      onFocus: () => highlight(colors),
    }
  }
  return { open, itemEvents, highlight, clear }
}
