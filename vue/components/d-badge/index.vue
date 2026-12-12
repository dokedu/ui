<script setup lang="ts">
// A short status or count label. Icons go in the slot next to the text and size themselves.
type Tone = "neutral" | "danger" | "success" | "warning" | "info" | "purple"

const { variant = "soft", tone = "neutral" } = defineProps<{
  variant?: "soft" | "solid" | "outline"
  tone?: Tone
}>()

const tones = {
  neutral: {
    soft: "bg-tint-subtle-solid text-neutral-strong",
    solid: "bg-primary text-on-primary",
    outline: "border-neutral text-neutral-strong",
  },
  danger: {
    soft: "bg-danger-subtle text-danger",
    solid: "bg-danger text-on-danger",
    outline: "border-danger text-danger",
  },
  success: {
    soft: "bg-success-subtle text-success",
    solid: "bg-success text-on-success",
    outline: "border-success text-success",
  },
  warning: {
    soft: "bg-warn-subtle text-warn",
    solid: "bg-warn text-on-warn",
    outline: "border-warn text-warn",
  },
  info: {
    soft: "bg-info-subtle text-info",
    solid: "bg-info text-on-info",
    outline: "border-info text-info",
  },
  purple: {
    soft: "bg-purple-subtle text-purple-strong",
    solid: "bg-purple text-on-purple",
    outline: "border-purple text-purple-strong",
  },
} as const satisfies Record<Tone, Record<string, string>>
</script>

<template>
  <span
    class="inline-flex w-fit shrink-0 items-center justify-center gap-1 overflow-hidden rounded-full font-medium whitespace-nowrap select-none h-5 px-2 text-xs [&>svg]:size-3"
    :class="[tones[tone][variant], variant === 'outline' && 'border']"
  >
    <slot />
  </span>
</template>
