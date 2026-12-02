<script setup lang="ts">
// The drawer's actions, right-aligned at the bottom, pinned there while the body scrolls. `leading` sits on the left.
defineOptions({ inheritAttrs: false })
defineSlots<{ default?: () => unknown; leading?: () => unknown }>()
</script>

<template>
  <!-- Pushes the footer to the bottom of a short body and keeps it apart from a long one -->
  <div aria-hidden="true" class="mt-auto h-5 shrink-0" />
  <div
    data-drawer-footer
    v-bind="$attrs"
    class="sticky bottom-0 -mx-5 flex shrink-0 items-center justify-end gap-2 border-t border-neutral-subtle bg-layer-2 px-5 py-3"
  >
    <div v-if="$slots.leading" class="mr-auto flex items-center gap-2"><slot name="leading" /></div>
    <slot />
  </div>
</template>
