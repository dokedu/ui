<script setup lang="ts">
// The dialog's actions, right-aligned, pinned to the bottom while the body scrolls. `leading` sits on the left.
defineSlots<{ default?: () => unknown; leading?: () => unknown }>()
</script>

<template>
  <div
    data-dialog-footer
    class="sticky bottom-0 -mx-5 mt-5 flex shrink-0 items-center justify-end gap-2 border-t border-neutral-subtle bg-layer-2 px-5 py-3"
  >
    <div v-if="$slots.leading" class="mr-auto flex items-center gap-2"><slot name="leading" /></div>
    <slot />
  </div>
</template>
