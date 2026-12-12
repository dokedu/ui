<script setup lang="ts">
// A cell in a row. Text stays on one line unless `wrap`. `truncate` cuts long text with an ellipsis and shows all of
// it in a tooltip on hover; truncating columns share the width the others leave.

import { ref, inject, useTemplateRef } from "vue"

import DTooltip from "#/components/d-tooltip/index.vue"
import { tableCellBase, tableCellSections, tableAligns, tableSectionKey, type TableAlign } from "#/utils/table"

const {
  align = "left",
  numeric = false,
  shrink = false,
  wrap = false,
  truncate = false,
  colspan,
} = defineProps<{
  align?: TableAlign
  /** Right-aligned with tabular figures, for numbers and amounts */
  numeric?: boolean
  /** Only as wide as its content, for checkboxes and actions */
  shrink?: boolean
  /** Lets long text wrap onto more lines */
  wrap?: boolean
  /** Cuts long text with an ellipsis; a tooltip shows all of it */
  truncate?: boolean
  /** Spans this many columns, e.g. for a message across the whole table */
  colspan?: number
}>()
defineSlots<{ default?: () => unknown }>()

const section = inject(tableSectionKey, "body")

// Measured on hover, so only text that's actually cut off gets a tooltip
const text = useTemplateRef("text")
const clipped = ref("")
function measure() {
  const element = text.value
  clipped.value = element && element.scrollWidth > element.clientWidth ? (element.textContent ?? "").trim() : ""
}
</script>

<template>
  <td
    :colspan="colspan"
    :class="[
      tableCellBase,
      tableCellSections[section],
      tableAligns[numeric ? 'right' : align],
      numeric && 'tabular-nums',
      shrink && 'w-px',
      wrap ? 'whitespace-normal' : 'whitespace-nowrap',
      truncate && 'w-full max-w-0 min-w-32',
    ]"
  >
    <d-tooltip v-if="truncate" :content="clipped" :disabled="!clipped">
      <span ref="text" class="block truncate" @pointerenter="measure"><slot /></span>
    </d-tooltip>
    <slot v-else />
  </td>
</template>
