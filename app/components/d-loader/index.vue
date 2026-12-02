<script setup lang="ts">
// A loading indicator in the current text color. `variant` picks its shape: `spinner` for controls and short waits,
// `grid` for a quieter pulse, e.g. a step that is still running. Set `label` to say what is loading.
const {
  variant = "spinner",
  size = "md",
  label = "Loading",
} = defineProps<{ variant?: "spinner" | "grid"; size?: "lg" | "md" | "sm"; label?: string }>()

const sizes = { lg: "size-5", md: "size-4", sm: "size-3.5" } as const
const gaps = { lg: "gap-0.5", md: "gap-0.5", sm: "gap-px" } as const

// The pulse runs diagonally from the top left corner
const dots = Array.from({ length: 9 }, (_, i) => `${(Math.floor(i / 3) + (i % 3)) * 100}ms`)
</script>

<template>
  <span role="status" :aria-label="label" class="inline-flex shrink-0" :class="sizes[size]">
    <!-- Reduced motion keeps it moving, slower: a still loader would read as stuck -->
    <svg
      v-if="variant === 'spinner'"
      viewBox="0 0 16 16"
      fill="none"
      aria-hidden="true"
      class="size-full animate-spin motion-reduce:[animation-duration:2.5s]"
    >
      <circle cx="8" cy="8" r="6.25" stroke="currentColor" stroke-width="1.5" opacity="0.25" />
      <path d="M8 1.75A6.25 6.25 0 0 1 14.25 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
    </svg>
    <span v-else aria-hidden="true" class="grid size-full grid-cols-3 grid-rows-3" :class="gaps[size]">
      <span
        v-for="(delay, i) in dots"
        :key="i"
        class="animate-grid-dot rounded-[1px] bg-current motion-reduce:[animation-duration:3s]"
        :style="{ animationDelay: delay }"
      />
    </span>
  </span>
</template>
