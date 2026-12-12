<script setup lang="ts">
// The panel: title, optional description and a close button, then the body, filling the height of the screen

import { DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogTitle } from "reka-ui"

import DButton from "#/components/d-button/index.vue"
import DIconClose from "#icons/close"

// The root is a portal, so class and other attributes go on the panel instead
defineOptions({ inheritAttrs: false })

const {
  title,
  description,
  side = "right",
  size = "md",
  flush = false,
} = defineProps<{
  title: string
  description?: string
  side?: "right" | "left"
  size?: "sm" | "md" | "lg"
  /** Drops the body padding for content that brings its own, like a sidebar or list */
  flush?: boolean
}>()

const sides = {
  right:
    "right-3 motion-safe:data-[state=closed]:animate-slide-out-right motion-safe:data-[state=open]:animate-slide-in-right",
  left: "left-3 motion-safe:data-[state=closed]:animate-slide-out-left motion-safe:data-[state=open]:animate-slide-in-left",
} as const

const sizes = {
  sm: "w-[min(24rem,calc(100vw-1.5rem))]",
  md: "w-[min(28rem,calc(100vw-1.5rem))]",
  lg: "w-[min(40rem,calc(100vw-1.5rem))]",
} as const
</script>

<template>
  <DialogPortal>
    <DialogOverlay
      class="fixed inset-0 z-50 bg-overlay motion-safe:data-[state=closed]:animate-fade-out motion-safe:data-[state=open]:animate-fade-in"
    />
    <!-- Without a description, an explicit undefined tells reka-ui it's left out on purpose -->
    <DialogContent
      v-bind="{ ...$attrs, ...(description ? {} : { 'aria-describedby': undefined }) }"
      class="fixed inset-y-3 z-50 flex flex-col overflow-hidden text-sm text-neutral outline-none rounded-xl material-xl"
      :class="[sides[side], sizes[size]]"
    >
      <header class="flex shrink-0 items-start gap-3 border-b border-neutral-subtle px-5 py-4">
        <div class="flex min-w-0 flex-1 flex-col gap-1">
          <DialogTitle class="text-base leading-6 font-semibold text-neutral-strong">{{ title }}</DialogTitle>
          <DialogDescription v-if="description" class="text-neutral-subtle">{{ description }}</DialogDescription>
        </div>
        <DialogClose as-child>
          <d-button variant="ghost" size="sm" aria-label="Close" class="-mr-1.5">
            <template #leading><d-icon-close /></template>
          </d-button>
        </DialogClose>
      </header>
      <div v-if="flush" class="flex min-h-0 flex-1 flex-col">
        <slot />
      </div>
      <div
        v-else
        class="flex min-h-0 flex-1 flex-col overflow-y-auto overscroll-contain px-5 pt-5 not-has-[>[data-drawer-footer]]:pb-5"
      >
        <slot />
      </div>
    </DialogContent>
  </DialogPortal>
</template>
