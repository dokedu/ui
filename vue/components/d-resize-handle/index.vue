<script setup lang="ts">
// A drag handle on one edge of a panel, to resize it: left or right changes the width, top or bottom the height. Put
// it inside the relatively positioned panel and apply the model (pixels) to the panel's size. Arrow keys step 16px
// (Shift 64px), Home and End jump to the limits.
//   <aside id="list" class="relative" :style="{ width: `${width}px` }">
//     <d-resize-handle v-model="width" controls="list" label="List" :min="200" :max="480" />
//   </aside>

import { computed, shallowRef } from "vue"

const {
  edge = "right",
  min,
  max,
  label,
  controls,
  highlightOnHover = true,
} = defineProps<{
  edge?: "left" | "right" | "top" | "bottom"
  min: number
  max: number
  label: string
  /** The id of the panel it resizes */
  controls: string
  /** Shows the line on hover and while dragging; keyboard focus always shows it */
  highlightOnHover?: boolean
}>()
const size = defineModel<number>({ required: true })

const horizontal = computed(() => edge === "top" || edge === "bottom")
// Dragging toward the panel's far side grows it: right and bottom edges grow with the pointer, left and top against it
const direction = computed(() => (edge === "right" || edge === "bottom" ? 1 : -1))
const drag = shallowRef<{ id: number; start: number; size: number }>()
const position = (event: PointerEvent) => (horizontal.value ? event.clientY : event.clientX)

function resize(next: number) {
  size.value = Math.min(max, Math.max(min, next))
}
function start(event: PointerEvent) {
  if (drag.value || event.button !== 0 || !event.isPrimary) return
  // No text selection while dragging; pointer capture keeps the drag (and the cursor) on this handle when the pointer
  // outruns it
  event.preventDefault()
  ;(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId)
  drag.value = { id: event.pointerId, start: position(event), size: size.value }
}
function move(event: PointerEvent) {
  if (drag.value?.id !== event.pointerId) return
  resize(drag.value.size + (position(event) - drag.value.start) * direction.value)
}
function stop(event: PointerEvent) {
  if (drag.value?.id === event.pointerId) drag.value = undefined
}
function keydown(event: KeyboardEvent) {
  const step = (event.shiftKey ? 64 : 16) * direction.value
  const [back, forward] = horizontal.value ? ["ArrowUp", "ArrowDown"] : ["ArrowLeft", "ArrowRight"]
  if (event.key === forward) resize(size.value + step)
  else if (event.key === back) resize(size.value - step)
  else if (event.key === "Home") resize(min)
  else if (event.key === "End") resize(max)
  else return
  event.preventDefault()
}
</script>

<template>
  <!-- An 8px hit area centered on the edge, with a 1px line in its middle; keyboard focus thickens the line -->
  <div
    role="separator"
    tabindex="0"
    :aria-orientation="horizontal ? 'horizontal' : 'vertical'"
    :aria-label="label"
    :aria-controls="controls"
    :aria-valuemin="min"
    :aria-valuemax="max"
    :aria-valuenow="size"
    :aria-valuetext="`${size} px`"
    class="absolute z-20 touch-none outline-none select-none after:pointer-events-none after:absolute after:bg-accent after:opacity-0 after:transition-opacity after:duration-100 focus-visible:after:bg-(--ring-color-focus) focus-visible:after:opacity-100"
    :class="[
      edge === 'right' && 'inset-y-0 -right-1 w-2',
      edge === 'left' && 'inset-y-0 -left-1 w-2',
      edge === 'top' && 'inset-x-0 -top-1 h-2',
      edge === 'bottom' && 'inset-x-0 -bottom-1 h-2',
      horizontal
        ? 'cursor-ns-resize after:inset-x-0 after:top-1/2 after:h-px after:-translate-y-1/2 focus-visible:after:h-0.5'
        : 'cursor-ew-resize after:inset-y-0 after:left-1/2 after:w-px after:-translate-x-1/2 focus-visible:after:w-0.5',
      highlightOnHover && 'hover:after:opacity-100',
      highlightOnHover && drag && 'after:opacity-100',
    ]"
    @pointerdown="start"
    @pointermove="move"
    @pointerup="stop"
    @pointercancel="stop"
    @lostpointercapture="stop"
    @keydown="keydown"
  />
</template>
