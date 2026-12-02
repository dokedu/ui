<script setup lang="ts">
// A placeholder shape while content loads. Size it with classes: `<d-skeleton shape="text" class="w-32" />`.
// Hidden from assistive tech; mark the loading region with aria-busy instead.
const { shape = "block" } = defineProps<{ shape?: "block" | "text" | "circle" }>()

const shapes = {
  block: "rounded-lg",
  text: "h-3.5 rounded-full",
  circle: "aspect-square rounded-full",
} as const
</script>

<template>
  <div aria-hidden="true" class="bg-tint motion-safe:animate-pulse" :class="shapes[shape]" />
</template>
