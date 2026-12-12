import { tryOnScopeDispose } from "@vueuse/core"
import { ref, computed, watch, readonly, getCurrentInstance, type App } from "vue"
import type { ComputedRef, InjectionKey, Ref } from "vue"

// Counts open dialogs, so one that opens another can step back (d-dialog and d-alert-dialog set data-nested on their
// panel). Each dialog takes the next level while open; it's nested when a dialog above it is open.
const stacks = new WeakMap<App, Ref<number>>()

export function useDialogStack(open: Ref<boolean>) {
  const app = getCurrentInstance()!.appContext.app
  const count = stacks.get(app) ?? ref(0)
  stacks.set(app, count)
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
