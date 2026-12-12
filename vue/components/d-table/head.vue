<script setup lang="ts">
// A column's heading in d-table-header, or a row's heading in d-table-body. Set its width with a class (`w-48`).
// With `sort` it becomes a button that asks for the next direction; the app sorts the rows:
//   <d-table-head :sort="sort.of('name')" @update:sort="sort.set('name', $event)">Name</d-table-head>

import { computed, inject } from "vue"

import {
  tableCellBase,
  tableCellSections,
  tableAligns,
  tableSectionKey,
  type TableAlign,
  type TableSortDirection,
} from "#/utils/table"
import DIconArrowDown from "#icons/arrow-down"
import DIconArrowUp from "#icons/arrow-up"
import DChevronUpDown from "#icons/chevron-up-down"

const {
  align = "left",
  numeric = false,
  shrink = false,
  sort,
} = defineProps<{
  align?: TableAlign
  /** Right-aligns the column, for numbers and amounts */
  numeric?: boolean
  /** Only as wide as its content, for checkboxes and actions */
  shrink?: boolean
  /** Makes the column sortable: `none` until it's the one the rows are sorted by */
  sort?: TableSortDirection | "none"
}>()
const emit = defineEmits<{ "update:sort": [direction: TableSortDirection] }>()
defineSlots<{ default?: () => unknown }>()

const section = inject(tableSectionKey, "header")
const alignment = computed<TableAlign>(() => (numeric ? "right" : align))
</script>

<template>
  <th
    :scope="section === 'body' ? 'row' : 'col'"
    :aria-sort="sort"
    class="font-normal"
    :class="[
      tableCellBase,
      tableCellSections[section],
      tableAligns[alignment],
      numeric && 'tabular-nums',
      shrink && 'w-px whitespace-nowrap',
    ]"
  >
    <button
      v-if="sort !== undefined"
      type="button"
      class="group/sort -mx-1.5 inline-flex h-7 max-w-[calc(100%+--spacing(3))] items-center gap-1 rounded-md px-1.5 outline-none select-none group-data-[size=sm]/table:h-6 hover:bg-tint hover:text-neutral-strong focus-visible:ring-2 focus-visible:ring-focus active:bg-tint-strong"
      :class="[sort !== 'none' && 'text-neutral-strong', alignment === 'right' && 'flex-row-reverse']"
      @click="emit('update:sort', sort === 'ascending' ? 'descending' : 'ascending')"
    >
      <span class="truncate"><slot /></span>
      <d-icon-arrow-up v-if="sort === 'ascending'" class="size-3.5 shrink-0" />
      <d-icon-arrow-down v-else-if="sort === 'descending'" class="size-3.5 shrink-0" />
      <d-chevron-up-down
        v-else
        class="size-3.5 shrink-0 text-neutral-weak opacity-0 group-hover/sort:opacity-100 group-focus-visible/sort:opacity-100"
      />
    </button>
    <slot v-else />
  </th>
</template>
