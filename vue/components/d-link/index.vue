<script setup lang="ts">
// A text link, for running text, short "Learn more" style actions and metadata like a repository or a commit. Takes
// its size from the surrounding text. `variant="plain"` keeps the text color and only underlines on hover. External
// URLs open in a new tab unless `newTab` says otherwise. Without `to` it renders the same text, not linked.

import { computed } from "vue"
import type { RouteLocationRaw } from "vue-router"

import NavigationLink from "#/navigation-link.vue"

const {
  to,
  newTab = undefined,
  variant = "accent",
  truncate = false,
} = defineProps<{
  to?: RouteLocationRaw | null
  newTab?: boolean
  variant?: "accent" | "plain"
  truncate?: boolean
}>()
defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()

const opensNewTab = computed(() => newTab ?? (typeof to === "string" && /^https?:\/\//i.test(to)))

const variants = {
  accent: "text-accent hover:text-accent-strong",
  plain: "",
} as const
</script>

<template>
  <NavigationLink
    v-if="to"
    :to="to"
    v-bind="opensNewTab ? { target: '_blank', rel: 'noopener noreferrer' } : {}"
    class="inline-flex items-center gap-1 rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-2 focus-visible:ring-focus"
    :class="[variants[variant], truncate && 'max-w-full min-w-0']"
  >
    <span v-if="$slots.leading" class="flex shrink-0 items-center [&>svg]:size-[1em]"><slot name="leading" /></span>
    <span :class="truncate && 'truncate'"><slot /></span>
    <span v-if="$slots.trailing" class="flex shrink-0 items-center [&>svg]:size-[1em]"><slot name="trailing" /></span>
  </NavigationLink>
  <span v-else class="inline-flex items-center gap-1" :class="truncate && 'max-w-full min-w-0'">
    <span v-if="$slots.leading" class="flex shrink-0 items-center [&>svg]:size-[1em]"><slot name="leading" /></span>
    <span :class="truncate && 'truncate'"><slot /></span>
    <span v-if="$slots.trailing" class="flex shrink-0 items-center [&>svg]:size-[1em]"><slot name="trailing" /></span>
  </span>
</template>
