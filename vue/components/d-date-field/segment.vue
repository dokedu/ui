<script setup lang="ts">
// One segment of d-date-field, d-date-range-field or d-time-field, rendered by reka's segment part through as-child:
//   <DateFieldInput :part="part" as-child><d-date-field-segment :literal="part === 'literal'">…</d-date-field-segment></DateFieldInput>
const { literal = false } = defineProps<{
  /** Separators like slashes and colons, which can't be focused */
  literal?: boolean
}>()
</script>

<template>
  <div
    :class="
      literal
        ? 'text-neutral-weak'
        : 'rounded-sm px-0.5 caret-transparent outline-none focus:bg-tint data-placeholder:text-neutral-weak data-disabled:pointer-events-none'
    "
  >
    <slot />
  </div>
</template>
