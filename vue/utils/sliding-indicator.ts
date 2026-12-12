import { unrefElement, useMutationObserver, useResizeObserver } from "@vueuse/core"
import type { MaybeElementRef } from "@vueuse/core"
import { ref, computed, watch, shallowRef, onMounted, nextTick, toValue } from "vue"
import type { MaybeRefOrGetter } from "vue"

// Places one indicator under the selected item of a row (d-pill, d-tabs-list), so it can slide between items instead
// of each item drawing its own. Items are the container's direct children; the selected one has data-state="active"
// (reka-ui Tabs) or "on" (ToggleGroup). The container must be positioned, since items are measured from it.
// `settled` turns true a frame after the first placement, so the indicator only animates on later changes.
export function useSlidingIndicator(container: MaybeElementRef, enabled: MaybeRefOrGetter<boolean>) {
  const box = shallowRef<{ x: number; width: number }>()
  const settled = ref(false)
  // Items can change size without the row changing (fonts, a count), so each one is watched too
  const items = shallowRef<HTMLElement[]>([])

  function measure() {
    const root = unrefElement(container) as HTMLElement | null | undefined
    if (!root || !toValue(enabled)) return
    if (root.children.length !== items.value.length) items.value = [...root.children] as HTMLElement[]
    const selected = root.querySelector<HTMLElement>(':scope > [data-state="active"], :scope > [data-state="on"]')
    box.value = selected ? { x: selected.offsetLeft, width: selected.offsetWidth } : undefined
  }

  useMutationObserver(container, measure, {
    subtree: true,
    childList: true,
    attributes: true,
    attributeFilter: ["data-state"],
  })
  useResizeObserver(() => [unrefElement(container), ...items.value], measure)
  onMounted(() => {
    measure()
    requestAnimationFrame(() => (settled.value = true))
  })
  watch(
    () => toValue(enabled),
    () => nextTick(measure),
  )

  const style = computed(() =>
    box.value ? { width: `${box.value.width}px`, transform: `translateX(${box.value.x}px)` } : { opacity: 0 },
  )
  // \`box\` for indicators drawn in pieces (d-pill): the selected item's x and width in the container
  return { style, settled, box }
}
