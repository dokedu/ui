<script setup lang="ts">
// A small rounded square in a tone's solid color with the icon in its on-color, e.g. in toasts and banners:
//   <d-tone-icon tone="success"><d-icon-check /></d-tone-icon>
// Like d-button it takes a tone and a variant: solid (default), soft or outline.
type Tone = "neutral" | "danger" | "success" | "warning" | "info" | "purple"

const {
  tone = "neutral",
  variant = "solid",
  size = "sm",
} = defineProps<{ tone?: Tone; variant?: "solid" | "soft" | "outline"; size?: "sm" | "lg" }>()
defineSlots<{ default?: () => unknown }>()

const tones = {
  neutral: { solid: "bg-primary text-on-primary", soft: "bg-tint text-neutral-strong", outline: "text-neutral-subtle" },
  danger: { solid: "bg-danger text-on-danger", soft: "bg-danger-subtle text-danger", outline: "text-danger" },
  success: { solid: "bg-success text-on-success", soft: "bg-success-subtle text-success", outline: "text-success" },
  warning: { solid: "bg-warn text-on-warn", soft: "bg-warn-subtle text-warn", outline: "text-warn" },
  info: { solid: "bg-info text-on-info", soft: "bg-info-subtle text-info", outline: "text-info" },
  purple: {
    solid: "bg-purple text-on-purple",
    soft: "bg-purple-subtle text-purple-strong",
    outline: "text-purple-strong",
  },
} as const satisfies Record<Tone, Record<"solid" | "soft" | "outline", string>>
</script>

<template>
  <span
    aria-hidden="true"
    class="flex shrink-0 items-center justify-center"
    :class="[
      tones[tone][variant],
      variant === 'outline' && 'material-default',
      // Icons at their native 16px, so their stroke stays as drawn; their own padding is the space to the square's edge
      size === 'sm' ? 'size-5.5 rounded-md [&>svg]:size-4' : 'size-10 rounded-lg [&>svg]:size-5',
    ]"
  >
    <slot />
  </span>
</template>
