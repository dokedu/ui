<script setup lang="ts">
// `line` underlines the active tab and sits on a page, `pill` is a compact switch inside a toolbar or card, and `plain`
// is a row of ghost buttons where the active one looks pressed. The underline, pill or pressed fill slides from tab to
// tab; `static` switches it in place.

import { TabsList } from "reka-ui"
import { computed, provide, useTemplateRef } from "vue"

import DPill from "#/components/d-pill/index.vue"
import { useSlidingIndicator } from "#/utils/sliding-indicator"
import { tabsListKey } from "#/utils/tabs"

const {
  variant = "line",
  size = "md",
  static: still = false,
} = defineProps<{
  variant?: "line" | "pill" | "plain"
  size?: "md" | "sm"
  /** Switches the selection in place instead of sliding it */
  static?: boolean
}>()

provide(tabsListKey, {
  get variant() {
    return variant
  },
  get size() {
    return size
  },
})

// The pill variant slides inside d-pill; line and plain draw their indicator here
const list = useTemplateRef("list")
const { style, settled } = useSlidingIndicator(list, () => !still && variant !== "pill")
const motion = computed(() => settled.value && "transition-[transform,width] duration-200 ease-out-quint")
</script>

<template>
  <TabsList v-if="variant === 'pill'" as-child>
    <d-pill :size="size" :static="still"><slot /></d-pill>
  </TabsList>
  <!-- Animated, the shared fill replaces each active button's own: its surface (first child) turns transparent -->
  <TabsList
    v-else-if="variant === 'plain'"
    ref="list"
    class="relative isolate flex items-center gap-1"
    :class="!still && '[&>[data-state=active]>span[aria-hidden]:first-child]:bg-transparent'"
  >
    <span
      v-if="!still"
      aria-hidden="true"
      class="pointer-events-none absolute inset-y-0 left-0 -z-10 rounded-lg bg-tint-strong motion-reduce:transition-none"
      :class="motion"
      :style="style"
    />
    <slot />
  </TabsList>
  <TabsList
    v-else
    ref="list"
    v-bind="{ 'data-size': size, 'data-animated': !still || undefined }"
    class="group/tabs-list relative flex items-center gap-1 border-b border-neutral-subtle"
  >
    <slot />
    <span
      v-if="!still"
      aria-hidden="true"
      class="pointer-events-none absolute -bottom-[1.5px] left-0 h-0.5 rounded-full bg-primary motion-reduce:transition-none"
      :class="motion"
      :style="style"
    />
  </TabsList>
</template>
