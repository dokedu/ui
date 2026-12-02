<script setup lang="ts">
// One row on a foundations page: a live preview, the utility with its value, and when to use it.
// Rows sit in a `divide-y divide-neutral-subtle` list; the row is a hover group for previews that play on hover.
const { token, value, description } = defineProps<{ token: string; value?: string; description?: string }>()
defineSlots<{ default?: () => unknown }>()
</script>

<template>
  <div class="group grid items-center gap-x-6 gap-y-3 py-5 sm:grid-cols-[minmax(0,1fr)_13rem_minmax(0,1fr)]">
    <div class="flex min-w-0 items-center text-neutral-strong"><slot /></div>
    <div class="flex min-w-0 flex-col gap-0.5">
      <code class="font-mono text-sm font-medium break-words text-neutral-strong">{{ token }}</code>
      <span v-if="value" class="text-sm break-words text-neutral-weak">{{ value }}</span>
    </div>
    <p v-if="description" class="text-sm leading-relaxed text-pretty text-neutral-subtle">{{ description }}</p>
  </div>
</template>
