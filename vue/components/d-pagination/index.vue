<script setup lang="ts">
// Page numbers with previous and next, on reka-ui's Pagination. Pages start at 1:
//   <d-pagination v-model:page="page" :total="240" :items-per-page="20" />

import {
  PaginationEllipsis,
  PaginationList,
  PaginationListItem,
  PaginationNext,
  PaginationPrev,
  PaginationRoot,
} from "reka-ui"
import { computed } from "vue"

import DChevronLeft from "#icons/chevron-left"
import DChevronRight from "#icons/chevron-right"

const {
  total,
  itemsPerPage = 10,
  siblingCount = 1,
  showEdges = true,
  size = "md",
  disabled = false,
  label = "Pagination",
  previousLabel = "Previous page",
  nextLabel = "Next page",
} = defineProps<{
  /** Number of items, not pages */
  total: number
  itemsPerPage?: number
  /** Pages shown on each side of the current one */
  siblingCount?: number
  /** Always shows the first and last page */
  showEdges?: boolean
  size?: "md" | "sm"
  disabled?: boolean
  label?: string
  previousLabel?: string
  nextLabel?: string
}>()
const page = defineModel<number>("page", { default: 1 })

const button = computed(() => [
  "inline-flex shrink-0 items-center justify-center rounded-lg text-sm tabular-nums text-neutral-subtle outline-none select-none hover:text-neutral-strong not-data-selected:hover:bg-tint not-data-selected:active:bg-tint-strong focus-visible:ring-2 focus-visible:ring-focus disabled:pointer-events-none disabled:opacity-40",
  size === "md" ? "h-8 min-w-8 px-1.5" : "h-7 min-w-7 px-1",
])
</script>

<template>
  <PaginationRoot
    v-model:page="page"
    :total="total"
    :items-per-page="itemsPerPage"
    :sibling-count="siblingCount"
    :show-edges="showEdges"
    :disabled="disabled"
    as="nav"
    :aria-label="label"
  >
    <PaginationList v-slot="{ items }" class="flex items-center gap-1">
      <PaginationPrev :class="button" :aria-label="previousLabel"><d-chevron-left class="size-4" /></PaginationPrev>
      <template v-for="(item, index) in items" :key="item.type === 'page' ? item.value : `ellipsis-${index}`">
        <PaginationListItem
          v-if="item.type === 'page'"
          :value="item.value"
          v-bind="{ 'data-selected-layer': '2' }"
          :class="[button, 'data-selected:text-neutral-strong data-selected:material-default']"
        >
          {{ item.value }}
        </PaginationListItem>
        <PaginationEllipsis
          v-else
          class="inline-flex items-center justify-center text-neutral-weak select-none"
          :class="size === 'md' ? 'h-8 min-w-8' : 'h-7 min-w-7'"
        >
          …
        </PaginationEllipsis>
      </template>
      <PaginationNext :class="button" :aria-label="nextLabel"><d-chevron-right class="size-4" /></PaginationNext>
    </PaginationList>
  </PaginationRoot>
</template>
