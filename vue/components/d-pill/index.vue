<script setup lang="ts">
// The look of d-tabs' pill variant and d-segmented, which wrap it with their own reka-ui parts (`as-child`).
// An internal building block: apps use d-tabs or d-segmented.
// The track is as tall as a control and the selected item fills its slot edge to edge. One shared indicator slides to
// the selected item; `static` has each item draw its own selection instead.
// The indicator is three pieces, so the slide only animates transforms (the compositor runs those, smooth even while
// the app is busy; a width animation stalls with the main thread): two caps that move, with the rounded ends and the
// ring's sides, and a middle that moves and stretches, with only the ring's top and bottom lines (a horizontal stretch
// leaves their thickness alone). The middle reaches 1px under the caps so no seam shows; each piece clips its shadow
// at the sides where it meets the next.

import { computed, useTemplateRef } from "vue"

import { useSlidingIndicator } from "#/utils/sliding-indicator"

const { size = "md", static: still = false } = defineProps<{ size?: "md" | "sm"; static?: boolean }>()

const track = useTemplateRef("track")
const { box, settled } = useSlidingIndicator(track, () => !still)

/** Cap width in px: at least the radius (rounded-lg). The middle is laid out 100px wide and scaled to the gap. */
const CAP = 10
const pieces = computed(() => {
  const b = box.value
  if (!b) return null
  const middle = Math.max(0, b.width - 2 * CAP) + 2
  return {
    start: { transform: `translateX(${b.x}px)` },
    middle: { transform: `translateX(${b.x + CAP - 1}px) scaleX(${middle / 100})` },
    end: { transform: `translateX(${b.x + b.width - CAP}px)` },
  }
})
const piece =
  "pointer-events-none absolute inset-y-0 left-0 border-y border-(--shadow-ring-color) bg-layer-3 shadow-sm motion-reduce:transition-none"
</script>

<template>
  <div
    ref="track"
    v-bind="{ 'data-size': size, 'data-animated': !still || undefined }"
    class="group/pill relative isolate inline-flex w-fit items-stretch rounded-lg bg-tint-subtle-solid"
    :class="size === 'md' ? 'h-8' : 'h-7'"
  >
    <template v-if="!still && pieces">
      <span
        aria-hidden="true"
        class="w-[100px] origin-left [clip-path:inset(-4px_0)]"
        :class="[piece, settled && 'transition-transform duration-200 ease-out-quint']"
        :style="pieces.middle"
      />
      <span
        aria-hidden="true"
        class="w-[10px] rounded-l-lg border-l [clip-path:inset(-4px_0_-4px_-4px)]"
        :class="[piece, settled && 'transition-transform duration-200 ease-out-quint']"
        :style="pieces.start"
      />
      <span
        aria-hidden="true"
        class="w-[10px] rounded-r-lg border-r [clip-path:inset(-4px_-4px_-4px_0)]"
        :class="[piece, settled && 'transition-transform duration-200 ease-out-quint']"
        :style="pieces.end"
      />
    </template>
    <slot />
  </div>
</template>
