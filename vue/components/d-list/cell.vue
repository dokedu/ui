<script setup lang="ts">
// A column inside a row. `grow` takes the free width; the #action slot holds a d-list-primary-action that covers the
// whole row
const { align = "left", grow = false } = defineProps<{ align?: "left" | "right"; grow?: boolean }>()
defineSlots<{ default?: () => unknown; action?: () => unknown }>()
</script>

<template>
  <div
    data-slot="list-cell"
    class="flex min-w-0 items-center rounded-[inherit] px-3 py-3 text-sm text-neutral-subtle group-data-[density=compact]/list-items:py-1 group-data-[density=menu]/list-items:px-2 group-data-[density=menu]/list-items:py-1"
    :class="grow && 'flex-1'"
  >
    <slot name="action" />
    <div class="flex min-w-0 flex-1 items-center gap-3" :class="align === 'right' && 'justify-end text-right'">
      <slot />
    </div>
  </div>
</template>
