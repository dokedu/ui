<script setup lang="ts">
// An item in d-pill, as tall as the track; selected through reka-ui's data-state (Tabs: active, ToggleGroup: on). In
// an animated track the shared indicator draws the selection, so the item only changes its text color.
// Icon-only items are square; give them an aria-label
const slots = defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()
</script>

<template>
  <button
    type="button"
    data-selected-layer="3"
    class="relative inline-flex h-full cursor-default items-center justify-center gap-1 rounded-lg text-sm text-nowrap text-neutral-subtle outline-none select-none hover:text-neutral-strong focus-visible:z-10 focus-visible:ring-2 focus-visible:ring-focus data-disabled:pointer-events-none data-disabled:opacity-40 data-[state=active]:text-neutral-strong data-[state=on]:text-neutral-strong not-group-data-animated/pill:data-[state=active]:bg-layer-3 not-group-data-animated/pill:data-[state=active]:shadow-[inset_0_0_0_1px_var(--shadow-ring-color),var(--shadow-sm)] not-group-data-animated/pill:data-[state=on]:bg-layer-3 not-group-data-animated/pill:data-[state=on]:shadow-[inset_0_0_0_1px_var(--shadow-ring-color),var(--shadow-sm)]"
    :class="
      slots.default
        ? 'group-data-[size=md]/pill:px-2.5 group-data-[size=sm]/pill:px-2'
        : 'group-data-[size=md]/pill:w-8 group-data-[size=sm]/pill:w-7'
    "
  >
    <span v-if="slots.leading" class="flex shrink-0 items-center [&>svg]:size-4"><slot name="leading" /></span>
    <span v-if="slots.default" class="px-0.5"><slot /></span>
    <span v-if="slots.trailing" class="flex shrink-0 items-center text-neutral-weak"><slot name="trailing" /></span>
  </button>
</template>
