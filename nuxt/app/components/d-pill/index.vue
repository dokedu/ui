<script setup lang="ts">
// The look of d-tabs' pill variant and d-segmented, which wrap it with their own reka-ui parts (`as-child`).
// An internal building block: apps use d-tabs or d-segmented.
// The track is as tall as a control and the selected item fills its slot edge to edge. One shared indicator slides to
// the selected item; `static` has each item draw its own selection instead.
const { size = "md", static: still = false } = defineProps<{ size?: "md" | "sm"; static?: boolean }>()

const track = useTemplateRef("track")
const { style, settled } = useSlidingIndicator(track, () => !still)
</script>

<template>
  <div
    ref="track"
    v-bind="{ 'data-size': size, 'data-animated': !still || undefined }"
    class="group/pill relative isolate inline-flex w-fit items-stretch rounded-lg bg-tint-subtle-solid"
    :class="size === 'md' ? 'h-8' : 'h-7'"
  >
    <span
      v-if="!still"
      aria-hidden="true"
      class="pointer-events-none absolute inset-y-0 left-0 rounded-lg bg-layer-3 shadow-[inset_0_0_0_1px_var(--shadow-ring-color),var(--shadow-sm)] motion-reduce:transition-none"
      :class="settled && 'transition-[transform,width] duration-200 ease-out-quint'"
      :style="style"
    />
    <slot />
  </div>
</template>
