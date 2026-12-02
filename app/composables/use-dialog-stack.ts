import type { ComputedRef, InjectionKey, Ref } from "vue"

// Counts open dialogs, so one that opens another can step back (d-dialog and d-alert-dialog set data-nested on their
// panel). Each dialog takes the next level while open; it's nested when a dialog above it is open.
export function useDialogStack(open: Ref<boolean>) {
  const count = useState("dokedu-ui-dialog-stack", () => 0)
  const level = ref<number>()

  function release() {
    if (level.value === undefined) return
    count.value = Math.max(0, count.value - 1)
    level.value = undefined
  }

  watch(
    open,
    (isOpen) => {
      if (isOpen && level.value === undefined) level.value = count.value++
      else if (!isOpen) release()
    },
    { immediate: true },
  )
  tryOnScopeDispose(release)

  const nested = computed(() => level.value !== undefined && level.value < count.value - 1)
  return { level: readonly(level), nested }
}

export const dialogNestedKey: InjectionKey<ComputedRef<boolean>> = Symbol("d-dialog-nested")
