<script setup lang="ts">
// A scroll container with thin overlay scrollbars that look the same on every OS and take no space, on reka-ui's
// ScrollArea. Give it a height (or max height) from outside:
//   <d-scroll-area class="h-64">...</d-scroll-area>

import { useMutationObserver, useResizeObserver, useScroll } from "@vueuse/core"
import { ScrollAreaCorner, ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb, ScrollAreaViewport } from "reka-ui"
import { computed, onMounted, nextTick, useTemplateRef } from "vue"
import type { HTMLAttributes } from "vue"

const {
  orientation = "vertical",
  type = "scroll",
  viewportClass,
  fade = true,
} = defineProps<{
  orientation?: "vertical" | "horizontal" | "both"
  /** When scrollbars show: `hover` while hovering or scrolling, `scroll` only while scrolling, or `always` */
  type?: "hover" | "scroll" | "auto" | "always"
  /** Classes for the element that scrolls, e.g. `overscroll-y-none` */
  viewportClass?: HTMLAttributes["class"]
  /** Fades an edge while there's more content past it */
  fade?: boolean
}>()

const bars = computed<("vertical" | "horizontal")[]>(() =>
  orientation === "both" ? ["vertical", "horizontal"] : [orientation],
)
const root = useTemplateRef("root")
// The element that scrolls, for resetting or restoring its position
const viewport = computed<HTMLElement | undefined>(() => root.value?.viewport)
defineExpose({ viewport })

const { arrivedState, measure } = useScroll(viewport)
// The content can grow while the viewport keeps its size (a web font loading, a wider line), so watch both. And
// measure once mounted: content that never scrolls or resizes would otherwise keep the default faded far edges
const content = computed(() => (viewport.value?.firstElementChild as HTMLElement | null | undefined) ?? undefined)
useResizeObserver([viewport, content], () => measure())
onMounted(() => nextTick(() => measure()))
useMutationObserver(viewport, () => measure(), { childList: true, subtree: true })
const fadeStyle = computed(() => {
  if (!fade) return undefined
  const size = "1.5rem"
  const edge = (arrived: boolean) => (arrived ? "0px" : size)
  const vertical = `linear-gradient(to bottom, transparent, black ${edge(arrivedState.top)}, black calc(100% - ${edge(arrivedState.bottom)}), transparent)`
  const horizontal = `linear-gradient(to right, transparent, black ${edge(arrivedState.left)}, black calc(100% - ${edge(arrivedState.right)}), transparent)`
  const image =
    orientation === "vertical" ? vertical : orientation === "horizontal" ? horizontal : `${vertical}, ${horizontal}`
  return { maskImage: image, maskComposite: "intersect" }
})
</script>

<template>
  <ScrollAreaRoot ref="root" :type="type" class="relative flex min-h-0 min-w-0 flex-col overflow-hidden">
    <ScrollAreaViewport
      class="min-h-0 w-full flex-1 rounded-[inherit] outline-none"
      :class="viewportClass"
      :style="fadeStyle"
    >
      <slot />
    </ScrollAreaViewport>
    <ScrollAreaScrollbar
      v-for="bar in bars"
      :key="bar"
      :orientation="bar"
      class="z-10 flex touch-none p-0.5 select-none data-[orientation=horizontal]:h-2.5 data-[orientation=horizontal]:flex-col data-[orientation=vertical]:w-2.5 motion-safe:data-[state=hidden]:animate-fade-out motion-safe:data-[state=visible]:animate-fade-in"
    >
      <ScrollAreaThumb
        class="relative flex-1 rounded-full bg-neutral-subtle transition-colors hover:bg-neutral before:absolute before:top-1/2 before:left-1/2 before:size-full before:min-h-6 before:min-w-6 before:-translate-1/2"
      />
    </ScrollAreaScrollbar>
    <ScrollAreaCorner v-if="orientation === 'both'" />
  </ScrollAreaRoot>
</template>
