<script setup lang="ts">
// Where useToast() notifications show. Mount it once, at the end of app.vue:
//   <d-toast-viewport />                 toasts pile up and fan out while hovered or focused
//   <d-toast-viewport mode="dedup" />    toasts sit in a list; a repeat pulses the open one instead of adding another
// F8 moves the focus to the newest toast.

import { ToastPortal, ToastProvider, ToastViewport, useToastManager } from "reka-ui"
import type { ToastObject } from "reka-ui"
import { computed, watch, defineComponent } from "vue"
import type { SlotsType } from "vue"

import DToast from "#/components/d-toast/index.vue"
import { useToast } from "#/composables/use-toast"
import type { ToastData, ToastMode } from "#/composables/use-toast"

type Position = "bottom-right" | "bottom-left" | "top-right" | "top-left"

const {
  mode = "stack",
  position = "bottom-right",
  duration = 5000,
  visibleToasts = 3,
  gap = 8,
  limit,
} = defineProps<{
  mode?: ToastMode
  position?: Position
  /** Milliseconds before a toast closes on its own */
  duration?: number
  /** Stack mode: toasts that peek out behind the newest one while collapsed */
  visibleToasts?: number
  /** Pixels between toasts, and how far each one peeks out of a collapsed stack */
  gap?: number
  /** Toasts shown at once; older ones wait hidden until newer ones close. Unlimited by default. */
  limit?: number
}>()

const { manager, mode: activeMode, dismissAll } = useToast()

// toast() needs the mode to pick ids; toasts made under the other mode would stack or merge the wrong way, so they go
watch(
  () => mode,
  (next) => {
    if (activeMode.value === next) return
    activeMode.value = next
    dismissAll()
  },
  { immediate: true },
)

// The provider lists its toasts only to its descendants, so the list renders through this child of it
const Toasts = defineComponent({
  slots: Object as SlotsType<{ default: { toasts: ToastObject<ToastData>[] } }>,
  setup(_, { slots }) {
    const { toasts } = useToastManager<ToastData>()
    return () => slots.default?.({ toasts: toasts.value })
  },
})

// Place in the stack, newest first, counting only open toasts so closing ones don't push the rest back
function stacked(toasts: ToastObject<ToastData>[]) {
  let open = 0
  return toasts.map((toast) => ({ toast, index: toast.open ? open++ : open }))
}

const side = computed(() => (position.startsWith("top") ? "top" : "bottom"))
const positions: Record<Position, string> = {
  "bottom-right": "right-4 bottom-4",
  "bottom-left": "bottom-4 left-4",
  "top-right": "top-4 right-4",
  "top-left": "top-4 left-4",
}
</script>

<template>
  <ToastProvider
    :toast-manager="manager"
    :duration="duration"
    :limit="limit"
    :swipe-direction="position.endsWith('left') ? 'left' : 'right'"
  >
    <Toasts v-slot="{ toasts }">
      <d-toast
        v-for="{ toast, index } in stacked(toasts)"
        :key="toast.id"
        :toast="toast"
        :side="side"
        :stack="mode === 'stack'"
        :behind="index > 0"
        :tucked="index >= visibleToasts"
      />
    </Toasts>
    <ToastPortal>
      <!-- Toasts are absolutely placed from the anchored edge; these variables feed their offsets -->
      <ToastViewport
        class="fixed z-100 m-0 w-[min(24rem,calc(100vw-2rem))] list-none p-0 outline-none"
        :class="positions[position]"
        v-bind="{ style: { '--toast-gap': `${gap}px`, '--toast-lift': side === 'top' ? 1 : -1 } }"
      />
    </ToastPortal>
  </ToastProvider>
</template>
