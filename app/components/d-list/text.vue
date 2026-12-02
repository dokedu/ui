<script setup lang="ts">
// A title with an optional description below it (beside it in `menu` density). Truncates unless `wrap`.
const { title, description, wrap = false } = defineProps<{ title?: string; description?: string; wrap?: boolean }>()
defineSlots<{ title?: () => unknown; description?: () => unknown }>()
</script>

<template>
  <div
    class="flex min-w-0 flex-1 flex-col gap-0.5 group-data-[density=menu]/list-items:flex-row group-data-[density=menu]/list-items:items-baseline group-data-[density=menu]/list-items:gap-2"
  >
    <div
      class="text-sm text-neutral-strong group-data-[density=menu]/list-items:max-w-full group-data-[density=menu]/list-items:shrink-0 group-data-[density=menu]/list-items:font-medium"
      :class="!wrap && 'truncate'"
    >
      <slot name="title">{{ title }}</slot>
    </div>
    <div
      v-if="description !== undefined || $slots.description"
      class="text-sm text-neutral-subtle group-data-[density=menu]/list-items:min-w-0"
      :class="!wrap && 'truncate'"
    >
      <slot name="description">{{ description }}</slot>
    </div>
  </div>
</template>
