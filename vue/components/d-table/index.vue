<script setup lang="ts">
// Rows and columns of data on a native <table>, scrolling on its own when it's wider (or taller) than its box.
// Sorting, filtering and paging stay in the app; useTableSort and useTableSelection hold the usual state.
//   <d-table aria-label="Members">
//     <d-table-header>
//       <d-table-row>
//         <d-table-head :sort="sort.of('name')" @update:sort="sort.set('name', $event)">Name</d-table-head>
//         <d-table-head numeric>Storage</d-table-head>
//       </d-table-row>
//     </d-table-header>
//     <d-table-body>
//       <d-table-row v-for="member in members" :key="member.id">
//         <d-table-cell>{{ member.name }}</d-table-cell>
//         <d-table-cell numeric>{{ member.storage }}</d-table-cell>
//       </d-table-row>
//     </d-table-body>
//   </d-table>
// Attributes (aria-label, aria-describedby) go on the <table>; class and style size the scrolling box.

import { useScroll } from "@vueuse/core"
import { computed, useTemplateRef, useAttrs } from "vue"
import type { HTMLAttributes, StyleValue } from "vue"

import DScrollArea from "#/components/d-scroll-area/index.vue"

defineOptions({ inheritAttrs: false })

const {
  size = "md",
  layout = "auto",
  layer = 1,
  stickyHeader = false,
  stickyColumn = false,
  busy = false,
} = defineProps<{
  size?: "md" | "sm"
  /**
   * `fixed` keeps column widths while rows change (sorting, paging), so nothing jumps. Give heads a width (`w-32`);
   * the others share what's left, and `shrink` doesn't apply. Text that doesn't fit is cut off.
   */
  layout?: "auto" | "fixed"
  /** The surface the table sits on, so sticky cells cover what scrolls under them: 1 for pages, 2 for cards */
  layer?: 0 | 1 | 2
  /** Keeps the header in view; the table needs a height or max height to scroll in */
  stickyHeader?: boolean
  /** Keeps the first column in view while the table scrolls sideways */
  stickyColumn?: boolean
  /** Marks the rows as loading for assistive tech, e.g. while skeleton rows show */
  busy?: boolean
}>()
defineSlots<{ default?: () => unknown }>()

const attrs = useAttrs()
const tableAttrs = computed(() => {
  const { class: _class, style: _style, ...rest } = attrs
  return rest
})

const surfaces = {
  0: "[--table-surface:var(--background-color-layer-0)]",
  1: "[--table-surface:var(--background-color-layer-1)]",
  2: "[--table-surface:var(--background-color-layer-2)]",
} as const

// The sticky column draws its edge only once something has scrolled under it
const area = useTemplateRef("area")
const viewport = computed<HTMLElement | undefined>(() => area.value?.viewport)
const { x } = useScroll(viewport)
</script>

<template>
  <d-scroll-area
    ref="area"
    orientation="both"
    :fade="false"
    :class="attrs.class as HTMLAttributes['class']"
    :style="attrs.style as StyleValue"
  >
    <table
      data-slot="table"
      :data-size="size"
      :data-layout="layout"
      :data-sticky-header="stickyHeader || undefined"
      :data-sticky-column="stickyColumn || undefined"
      :data-scrolled-x="(stickyColumn && x > 0) || undefined"
      :aria-busy="busy || undefined"
      class="group/table w-full border-separate border-spacing-0 text-left text-sm text-neutral-strong"
      :class="[surfaces[layer], layout === 'fixed' && 'table-fixed']"
      v-bind="tableAttrs"
    >
      <slot />
    </table>
  </d-scroll-area>
</template>
