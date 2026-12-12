<script setup lang="ts">
// The panel: the question, what happens, then the buttons

import {
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogOverlay,
  AlertDialogPortal,
  AlertDialogTitle,
} from "reka-ui"
import { computed, inject } from "vue"

import { dialogNestedKey } from "#/composables/use-dialog-stack"

// The root is a portal, so class and other attributes go on the panel instead
defineOptions({ inheritAttrs: false })

const {
  title,
  description,
  size = "sm",
} = defineProps<{
  title: string
  description?: string
  size?: "sm" | "md" | "lg"
}>()

const sizes = { sm: "max-w-sm", md: "max-w-lg", lg: "max-w-2xl" } as const

const nested = inject(
  dialogNestedKey,
  computed(() => false),
)
</script>

<template>
  <AlertDialogPortal>
    <AlertDialogOverlay
      class="fixed inset-0 z-50 bg-overlay motion-safe:data-[state=closed]:animate-fade-out motion-safe:data-[state=open]:animate-fade-in"
    />
    <!-- Without a description, an explicit undefined tells reka-ui it's left out on purpose. A dialog opened from this one
         sets data-nested, and this one steps back behind it -->
    <AlertDialogContent
      v-bind="{
        ...$attrs,
        ...(description ? {} : { 'aria-describedby': undefined }),
        'data-nested': nested || undefined,
      }"
      class="fixed top-[20dvh] left-1/2 z-50 flex max-h-[70dvh] w-[calc(100vw-2rem)] -translate-x-1/2 flex-col overflow-y-auto p-5 text-sm text-neutral outline-none rounded-xl material-xl motion-safe:data-[state=closed]:animate-pop-out motion-safe:data-[state=open]:animate-pop-in motion-safe:transition-[scale,translate,opacity] data-nested:-translate-y-2 data-nested:scale-[0.97] data-nested:opacity-80"
      :class="sizes[size]"
    >
      <div class="flex flex-col gap-1">
        <AlertDialogTitle class="text-base leading-6 font-semibold text-neutral-strong">{{ title }}</AlertDialogTitle>
        <AlertDialogDescription v-if="description" class="text-neutral-subtle">{{
          description
        }}</AlertDialogDescription>
      </div>
      <slot />
    </AlertDialogContent>
  </AlertDialogPortal>
</template>
