<script setup lang="ts">
// How far a task has come, on reka-ui's Progress. `value` null means the end isn't known yet and the bar pulses.
// Give it an aria-label (or aria-labelledby) that names the task.

import { ProgressIndicator, ProgressRoot } from "reka-ui"
import { computed } from "vue"

type Tone = "neutral" | "danger" | "success" | "warning" | "info" | "purple"

const {
  value = null,
  max = 100,
  tone = "neutral",
  size = "md",
} = defineProps<{ value?: number | null; max?: number; tone?: Tone; size?: "lg" | "md" | "sm" }>()

const tones = {
  neutral: "bg-primary",
  danger: "bg-danger",
  success: "bg-success",
  warning: "bg-warn",
  info: "bg-info",
  purple: "bg-purple",
} as const satisfies Record<Tone, string>

const sizes = { lg: "h-2", md: "h-1.5", sm: "h-1" } as const

const percent = computed(() => (value === null ? 100 : Math.min(100, Math.max(0, (value / max) * 100))))
</script>

<template>
  <ProgressRoot
    :model-value="value"
    :max="max"
    class="relative w-full overflow-hidden rounded-full bg-tint"
    :class="sizes[size]"
  >
    <ProgressIndicator
      class="size-full rounded-full transition-transform duration-300 ease-out data-[state=indeterminate]:opacity-60 motion-safe:data-[state=indeterminate]:animate-pulse motion-reduce:transition-none"
      :class="tones[tone]"
      :style="{ transform: `translateX(-${100 - percent}%)` }"
    />
  </ProgressRoot>
</template>
