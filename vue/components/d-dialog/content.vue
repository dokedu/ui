<script setup lang="ts">
// The panel: title, optional description and a close button, then the body

import { DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogTitle } from "reka-ui"
import { computed, inject } from "vue"

import DButton from "#/components/d-button/index.vue"
import { dialogNestedKey } from "#/composables/use-dialog-stack"
import DIconClose from "#icons/close"

// The root is a portal, so class and other attributes go on the panel instead
defineOptions({ inheritAttrs: false })

const {
  title,
  description,
  size = "md",
  closable = true,
} = defineProps<{
  title: string
  description?: string
  size?: "sm" | "md" | "lg"
  /** Shows the close button in the corner */
  closable?: boolean
}>()

const sizes = { sm: "max-w-sm", md: "max-w-lg", lg: "max-w-2xl" } as const

const nested = inject(
  dialogNestedKey,
  computed(() => false),
)
</script>

<template>
  <DialogPortal>
    <DialogOverlay
      class="fixed inset-0 z-50 bg-overlay motion-safe:data-[state=closed]:animate-fade-out motion-safe:data-[state=open]:animate-fade-in"
    />
    <!-- Without a description, an explicit undefined tells reka-ui it's left out on purpose. A dialog opened from this one
         sets data-nested, and this one steps back behind it -->
    <DialogContent
      v-bind="{
        ...$attrs,
        ...(description ? {} : { 'aria-describedby': undefined }),
        'data-nested': nested || undefined,
      }"
      class="fixed top-[12dvh] left-1/2 z-50 flex max-h-[76dvh] w-[calc(100vw-2rem)] -translate-x-1/2 flex-col overflow-hidden text-sm text-neutral outline-none rounded-xl material-xl motion-safe:data-[state=closed]:animate-pop-out motion-safe:data-[state=open]:animate-pop-in motion-safe:transition-[scale,translate,opacity] data-nested:-translate-y-2 data-nested:scale-[0.97] data-nested:opacity-80"
      :class="sizes[size]"
    >
      <header class="flex shrink-0 items-start gap-3 px-5 pt-5 pb-3">
        <div class="flex min-w-0 flex-1 flex-col gap-1">
          <DialogTitle class="text-base leading-6 font-semibold text-neutral-strong">{{ title }}</DialogTitle>
          <DialogDescription v-if="description" class="text-neutral-subtle">{{ description }}</DialogDescription>
        </div>
        <DialogClose v-if="closable" as-child>
          <d-button variant="ghost" size="sm" aria-label="Close" class="-mt-0.5 -mr-1.5">
            <template #leading><d-icon-close /></template>
          </d-button>
        </DialogClose>
      </header>
      <div
        class="flex min-h-0 flex-1 flex-col overflow-y-auto overscroll-contain px-5 pb-5 has-[>[data-dialog-footer]]:pb-0"
      >
        <slot />
      </div>
    </DialogContent>
  </DialogPortal>
</template>
