<script setup lang="ts">
// One notification: a title, an optional description, an action and a close button. Apps don't render it themselves;
// they call useToast() and mount d-toast-viewport once in app.vue:
//   const { toast } = useToast()
//   toast({ title: "Invite sent", description: "We emailed the team.", tone: "success" })
// It closes after its duration (paused while hovered or focused), on swipe, Escape, the close button or the action.

import { ToastAction, ToastClose, ToastDescription, ToastRoot, ToastTitle } from "reka-ui"
import type { ToastObject } from "reka-ui"
import { ref, computed, watch, nextTick, useTemplateRef } from "vue"

import DButton from "#/components/d-button/index.vue"
import type { ToastData } from "#/composables/use-toast"
import DIconClose from "#icons/close"
import DIconError from "#icons/error"
import DIconInfo from "#icons/info"
import DIconSuccess from "#icons/success"
import DIconWarning from "#icons/warning"

const {
  toast,
  side = "bottom",
  stack = false,
  behind = false,
  tucked = false,
} = defineProps<{
  toast: ToastObject<ToastData>
  /** The viewport edge toasts are anchored to */
  side?: "top" | "bottom"
  /** Collapse behind newer toasts until the viewport is hovered or focused */
  stack?: boolean
  /** A newer toast sits in front of this one */
  behind?: boolean
  /** Too deep in the stack to peek out while it's collapsed */
  tucked?: boolean
}>()

const tone = computed(() => toast.data?.tone ?? "neutral")
// The icon alone in its tone's color, no square behind it
const toneText = { success: "text-success", danger: "text-danger", warning: "text-warn", info: "text-info" } as const
const icons = {
  success: DIconSuccess,
  danger: DIconError,
  warning: DIconWarning,
  info: DIconInfo,
} as const

// reka-ui bumps updateKey when a dedup repeat lands on this toast. Dropping the attribute and forcing a style flush
// before setting it again restarts the pulse even mid-animation.
const panel = useTemplateRef("panel")
const pulsing = ref(false)
watch(
  () => toast.updateKey,
  async () => {
    pulsing.value = false
    await nextTick()
    void panel.value?.offsetWidth
    pulsing.value = true
  },
)

// Offsets come from reka-ui (--reka-toast-index, --reka-toast-offset-y, heights) and the viewport (--toast-gap,
// --toast-lift: -1 grows upwards from the bottom edge, 1 downwards from the top)
const spread =
  "transform-[translateY(calc(var(--toast-lift)*(var(--reka-toast-offset-y)_+_var(--reka-toast-index)*var(--toast-gap))))] h-(--reka-toast-height)"
const layout = computed(() =>
  stack
    ? [
        "data-expanded:transform-[translateY(calc(var(--toast-lift)*(var(--reka-toast-offset-y)_+_var(--reka-toast-index)*var(--toast-gap))))] data-expanded:h-(--reka-toast-height)",
        // Collapsed, each toast shrinks and peeks out by the gap, cut to the newest toast's height so only its edge
        // shows
        "not-data-expanded:transform-[translateY(calc(var(--toast-lift)*var(--reka-toast-index)*var(--toast-gap)))_scale(calc(1_-_var(--reka-toast-index)*0.05))] not-data-expanded:h-(--reka-toast-frontmost-height)",
        tucked && "not-data-expanded:pointer-events-none not-data-expanded:opacity-0",
      ]
    : spread,
)
</script>

<template>
  <ToastRoot
    :toast="toast"
    class="group/toast absolute inset-x-0 z-[calc(1000_-_var(--reka-toast-index))] outline-none transition-[transform,height,opacity] duration-400 ease-out-expo after:absolute after:inset-x-0 after:h-(--toast-gap) motion-reduce:transition-none data-limited:hidden data-[swipe=cancel]:translate-x-0 data-[swipe=cancel]:transition-[translate] data-[swipe=end]:translate-x-(--reka-toast-swipe-end-x) data-[swipe=move]:translate-x-(--reka-toast-swipe-move-x) motion-safe:data-[state=closed]:not-data-[swipe=end]:animate-pop-out motion-safe:data-[state=open]:animate-pop-in motion-safe:data-[swipe=end]:animate-fade-out"
    :class="[
      // The pseudo-element bridges the gap to the next toast, so moving between them doesn't collapse the stack
      side === 'top' ? 'top-0 origin-bottom after:top-full' : 'bottom-0 origin-top after:bottom-full',
      layout,
    ]"
  >
    <div
      ref="panel"
      class="h-full overflow-hidden rounded-xl material-lg motion-safe:data-pulse:animate-bump"
      v-bind="{ 'data-pulse': pulsing ? '' : undefined }"
      @animationend.self="pulsing = false"
    >
      <!-- Toasts behind the newest one show only their edge until the stack expands -->
      <div
        class="flex gap-2.5 px-3 py-2.5 text-sm transition-opacity duration-200 motion-reduce:transition-none"
        :class="[
          toast.description ? 'items-start' : 'items-center',
          stack && 'group-not-data-expanded/toast:opacity-[clamp(0,calc(1_-_var(--reka-toast-index)),1)]',
        ]"
      >
        <!-- A box one text line tall centers the icon on the title's first line, with or without a description -->
        <span v-if="tone !== 'neutral'" class="flex h-5 shrink-0 items-center" :class="toneText[tone]">
          <component :is="icons[tone]" class="size-4" />
        </span>
        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
          <ToastTitle class="text-neutral-strong" />
          <ToastDescription v-if="toast.description" class="text-neutral-subtle" />
        </div>
        <ToastAction v-if="toast.actionProps" as-child>
          <d-button size="sm" class="shrink-0">{{ toast.actionProps.label }}</d-button>
        </ToastAction>
        <ToastClose as-child>
          <d-button size="inline" variant="ghost" aria-label="Dismiss" class="shrink-0">
            <template #leading><d-icon-close /></template>
          </d-button>
        </ToastClose>
      </div>
    </div>
  </ToastRoot>
</template>
