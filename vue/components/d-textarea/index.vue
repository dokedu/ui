<script setup lang="ts">
// A multi-line text field that looks like d-input. `autosize` grows it with its content; `rows` stays the minimum.

import { useTextareaAutosize } from "@vueuse/core"
import { computed, inject, useTemplateRef } from "vue"

import { fieldKey } from "#/utils/field"

defineOptions({ inheritAttrs: false })

const {
  size = "md",
  autosize = false,
  maxHeight,
} = defineProps<{
  size?: "md" | "sm"
  autosize?: boolean
  /** With autosize, the height in pixels where it stops growing and scrolls instead */
  maxHeight?: number
}>()
const model = defineModel<string>({ default: "" })

const field = inject(fieldKey, undefined)

const textarea = useTemplateRef<HTMLTextAreaElement>("textarea")
// min-height rather than height, so `rows` still sets the starting size
useTextareaAutosize({
  element: computed(() => (autosize ? textarea.value : undefined)),
  input: model,
  styleProp: "minHeight",
  maxHeight,
})
</script>

<template>
  <textarea
    :id="field?.id"
    ref="textarea"
    v-model="model"
    :aria-describedby="field?.describedBy"
    :aria-invalid="field?.invalid || undefined"
    rows="3"
    v-bind="$attrs"
    class="block w-full min-w-0 text-sm leading-5 text-neutral-strong outline-none rounded-lg material-default placeholder:text-neutral-weak not-disabled:hover:[--material-edge:var(--shadow-ring-strong-color)] disabled:cursor-not-allowed disabled:opacity-40 not-aria-invalid:focus:[--material-edge:var(--ring-color-focus)] not-aria-invalid:focus:[--material-halo-color:var(--ring-color-focus-subtle)] not-aria-invalid:focus:[--material-halo-width:2px] aria-invalid:[--material-edge:var(--ring-color-danger)] aria-invalid:[--material-halo-color:var(--ring-color-danger-subtle)] aria-invalid:[--material-halo-width:2px]"
    :class="[size === 'md' ? 'px-2.5 py-1.5' : 'px-2 py-1', autosize ? 'resize-none' : 'resize-y']"
  />
</template>
