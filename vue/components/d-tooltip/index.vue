<script setup lang="ts">
// A short label next to its trigger, on hover or keyboard focus:
//   <d-tooltip content="Settings"><d-button aria-label="Settings">...</d-button></d-tooltip>
// It brings its own TooltipProvider, so apps need no setup; inside a d-tooltip-group it uses the group's instead. The
// tooltip only shows the label: an icon-only trigger still needs its own aria-label. Richer content goes in the
// `content` slot.
// One tooltip can serve many targets: pass the current one as `reference` and control `open`, without a default slot.

import { createReusableTemplate } from "@vueuse/core"
import { TooltipContent, TooltipPortal, TooltipProvider, TooltipRoot, TooltipTrigger } from "reka-ui"
import type { ReferenceElement } from "reka-ui"
import { inject } from "vue"

import { tooltipGroupKey } from "#/utils/tooltip"

const {
  content,
  side = "top",
  align = "center",
  disabled = false,
  delay = 300,
  open = undefined,
  reference,
} = defineProps<{
  content?: string
  side?: "top" | "right" | "bottom" | "left"
  align?: "start" | "center" | "end"
  /** Shows only the trigger */
  disabled?: boolean
  /** Milliseconds of hovering before it opens */
  delay?: number
  /** Opens and closes it from outside; leave unset to open on hover and focus */
  open?: boolean
  /** Positions it next to this element instead of the slot */
  reference?: ReferenceElement
}>()
// Not defineModel: an unset `open` keeps it opening on hover by itself
const emit = defineEmits<{ "update:open": [open: boolean] }>()

const slots = defineSlots<{ default?: () => unknown; content?: () => unknown }>()
const grouped = inject(tooltipGroupKey, false)
const [DefineTooltip, ReuseTooltip] = createReusableTemplate()
</script>

<template>
  <DefineTooltip>
    <TooltipRoot
      :open="open"
      :disabled="disabled || (!content && !slots.content)"
      @update:open="emit('update:open', $event)"
    >
      <TooltipTrigger v-if="reference" :reference="reference" as-child><span hidden /></TooltipTrigger>
      <TooltipTrigger v-else as-child>
        <slot />
      </TooltipTrigger>
      <TooltipPortal>
        <TooltipContent
          :side="side"
          :align="align"
          :side-offset="4"
          :collision-padding="8"
          class="z-50 max-w-xs origin-(--reka-tooltip-content-transform-origin) px-2 py-1 text-xs text-pretty text-neutral-strong select-none rounded-lg material-lg motion-safe:data-[state=closed]:animate-pop-out motion-safe:data-[state=delayed-open]:animate-pop-in"
        >
          <!-- No pop-in on an instant open: moving along a group, the next tooltip just appears -->
          <slot name="content">{{ content }}</slot>
        </TooltipContent>
      </TooltipPortal>
    </TooltipRoot>
  </DefineTooltip>
  <ReuseTooltip v-if="grouped" />
  <TooltipProvider v-else :delay-duration="delay">
    <ReuseTooltip />
  </TooltipProvider>
</template>
