<script setup lang="ts">
// Says how many rows are selected and holds what to do with them. Show it in place of the toolbar while
// something's selected, at the toolbar's size so nothing shifts; Clear emits `clear`.
//   <d-table-selection-bar v-if="selection.count" :count="selection.count" size="sm" @clear="selection.clear()">
//     <d-button size="sm">Archive</d-button>
//   </d-table-selection-bar>

import DButton from "#/components/d-button/index.vue"

const {
  count,
  label,
  clearLabel = "Clear",
  size = "md",
} = defineProps<{
  count: number
  /** Matches the controls of the toolbar it replaces; put buttons of the same size in it */
  size?: "md" | "sm"
  /** Replaces "3 selected", e.g. in another language */
  label?: string
  clearLabel?: string
}>()
const emit = defineEmits<{ clear: [] }>()
defineSlots<{ default?: () => unknown }>()
</script>

<template>
  <div
    data-slot="table-selection-bar"
    class="flex min-w-0 flex-wrap items-center gap-2 text-sm"
    :class="size === 'md' ? 'min-h-8' : 'min-h-7'"
  >
    <span aria-live="polite" class="mr-1 text-neutral-strong tabular-nums">{{ label ?? `${count} selected` }}</span>
    <slot />
    <d-button :size="size" variant="ghost" class="ml-auto" @click="emit('clear')">{{ clearLabel }}</d-button>
  </div>
</template>
