<script setup lang="ts">
// A person's or workspace's picture, on reka-ui's Avatar: shows initials from `name` until the image loads, or when it
// fails. `shape="square"` is for workspaces and organizations. The slot replaces the initials, e.g. with an icon.

import { AvatarFallback, AvatarImage, AvatarRoot } from "reka-ui"
import { computed } from "vue"

const {
  src,
  name = "",
  alt,
  size = "md",
  shape = "circle",
} = defineProps<{
  src?: string | null
  name?: string
  alt?: string
  size?: "lg" | "md" | "sm"
  shape?: "circle" | "square"
}>()

defineSlots<{ default?: () => unknown }>()

const sizes = {
  lg: { box: "size-10 text-sm", square: "rounded-lg" },
  md: { box: "size-8 text-xs", square: "rounded-lg" },
  sm: { box: "size-6 text-[0.625rem]", square: "rounded-md" },
} as const

// First letters of the first and last word: "Ada Lovelace" is "AL", "workspace" is "W"
const initials = computed(() => {
  const words = name.trim().split(/\s+/).filter(Boolean)
  if (words.length === 0) return ""
  const first = words[0]!.charAt(0)
  const last = words.length > 1 ? words.at(-1)!.charAt(0) : ""
  return (first + last).toUpperCase()
})
</script>

<template>
  <AvatarRoot
    v-bind="{ 'data-avatar': '' }"
    class="relative inline-flex shrink-0 items-center justify-center bg-layer-2 align-middle font-medium text-neutral-subtle select-none after:pointer-events-none after:absolute after:inset-0 after:rounded-[inherit] after:opacity-60 after:inset-shadow-border"
    :class="[sizes[size].box, shape === 'circle' ? 'rounded-full' : sizes[size].square]"
  >
    <AvatarImage v-if="src" :src="src" v-bind="{ alt: alt ?? name }" class="size-full rounded-[inherit] object-cover" />
    <!-- The delay keeps the initials from flashing while a cached image loads -->
    <AvatarFallback
      :delay-ms="src ? 400 : undefined"
      :role="alt || name ? 'img' : undefined"
      :aria-label="alt || name || undefined"
      class="flex size-full items-center justify-center leading-none [&>svg]:size-1/2"
    >
      <slot>{{ initials }}</slot>
    </AvatarFallback>
  </AvatarRoot>
</template>
