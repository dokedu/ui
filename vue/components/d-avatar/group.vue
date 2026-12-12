<script setup lang="ts">
// Overlapping avatars, e.g. who is in a team. Give the group the size and shape of its avatars; `overflow` adds a "+N"
// in front for the ones left out. Each avatar is masked where the next one overlaps, so it works on any background.
//   <d-avatar-group :overflow="3">
//     <d-avatar name="Ada Lovelace" />
//     <d-avatar name="Grace Hopper" />
//   </d-avatar-group>
const {
  size = "md",
  shape = "circle",
  overflow = 0,
} = defineProps<{ size?: "lg" | "md" | "sm"; shape?: "circle" | "square"; overflow?: number }>()

const sizes = {
  lg: {
    vars: "[--avatar-size:2.5rem] [--avatar-overlap:0.625rem] [--avatar-radius:0.5rem]",
    more: "size-10 text-sm",
    square: "rounded-lg",
  },
  md: {
    vars: "[--avatar-size:2rem] [--avatar-overlap:0.5rem] [--avatar-radius:0.5rem]",
    more: "size-8 text-xs",
    square: "rounded-lg",
  },
  sm: {
    vars: "[--avatar-size:1.5rem] [--avatar-overlap:0.375rem]",
    more: "size-6 text-[0.625rem]",
    square: "rounded-md",
  },
} as const

const radius = {
  circle: "[--avatar-next-radius:calc(var(--avatar-size)/2)]",
  square: "[--avatar-next-radius:var(--avatar-radius)]",
} as const
</script>

<template>
  <div
    class="isolate flex items-center *:relative *:-ml-(--avatar-overlap) *:first:ml-0 [&>*:not(:last-child)]:avatar-cutout"
    :class="[sizes[size].vars, radius[shape]]"
  >
    <slot />
    <span
      v-if="overflow > 0"
      class="relative inline-flex shrink-0 items-center justify-center bg-layer-2 font-medium text-neutral-subtle tabular-nums select-none after:pointer-events-none after:absolute after:inset-0 after:rounded-[inherit] after:opacity-60 after:inset-shadow-border"
      :class="[sizes[size].more, shape === 'circle' ? 'rounded-full' : sizes[size].square]"
      >+{{ overflow }}</span
    >
  </div>
</template>
