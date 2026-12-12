<script setup lang="ts">
// Free-form values (keywords, domains, labels) typed as removable chips, on reka-ui's TagsInput: Enter, the delimiter,
// pasting or leaving the field adds a tag; Backspace in the empty field selects the last one, then removes it.
// A button inside (calendar, show password) drops its own focus ring for a tint: the field already shows focus

import { TagsInputInput, TagsInputItem, TagsInputItemDelete, TagsInputItemText, TagsInputRoot } from "reka-ui"
import { computed, inject, useTemplateRef } from "vue"

import { fieldKey } from "#/utils/field"
import DIconClose from "#icons/close"

defineOptions({ inheritAttrs: false })

const {
  placeholder,
  size = "md",
  disabled = false,
  delimiter = ",",
  duplicate = false,
  max = 0,
  required = false,
  name,
} = defineProps<{
  placeholder?: string
  size?: "md" | "sm"
  disabled?: boolean
  /** Typing or pasting this splits the text into tags */
  delimiter?: string | RegExp
  /** Allows the same tag twice */
  duplicate?: boolean
  /** The most tags allowed; 0 for no limit */
  max?: number
  required?: boolean
  /** Submits the tags with a surrounding form */
  name?: string
}>()

const model = defineModel<string[]>({ default: () => [] })

const field = inject(fieldKey, undefined)
const root = useTemplateRef<{ $el: HTMLElement }>("root")

// The input is at least as wide as its placeholder, so a full row wraps it to the next line instead of clipping it
const inputMinWidth = computed(() => (placeholder ? `calc(${placeholder.length}ch + 0.75rem)` : undefined))

// The chips leave gaps around the input; a click anywhere in the box should still start typing
function focusInput(event: MouseEvent) {
  if (event.target === root.value?.$el) root.value.$el.querySelector("input")?.focus()
}
</script>

<template>
  <TagsInputRoot
    :id="field?.id"
    ref="root"
    v-model="model"
    :disabled="disabled"
    :delimiter="delimiter"
    :duplicate="duplicate"
    :max="max"
    :required="required"
    :name="name"
    add-on-paste
    add-on-blur
    class="flex w-full min-w-0 cursor-text flex-wrap items-center gap-1 px-1 py-1 text-sm text-neutral-strong rounded-lg material-default [&_button:focus-visible]:outline-none [&_button:focus-visible]:text-neutral-strong [&_button:focus-visible>span:first-child]:bg-tint not-data-disabled:not-focus-within:hover:[--material-edge:var(--shadow-ring-strong-color)] data-disabled:cursor-not-allowed data-disabled:opacity-40 not-has-aria-invalid:focus-within:[--material-edge:var(--ring-color-focus)] not-has-aria-invalid:focus-within:[--material-halo-color:var(--ring-color-focus-subtle)] not-has-aria-invalid:focus-within:[--material-halo-width:2px] has-aria-invalid:[--material-edge:var(--ring-color-danger)] has-aria-invalid:[--material-halo-color:var(--ring-color-danger-subtle)] has-aria-invalid:[--material-halo-width:2px]"
    :class="size === 'md' ? 'min-h-8' : 'min-h-7'"
    v-bind="{ onClick: focusInput }"
  >
    <TagsInputItem
      v-for="tag in model"
      :key="tag"
      :value="tag"
      class="flex max-w-full min-w-0 items-center gap-0.5 rounded-md bg-tint pr-0.5 text-neutral-strong outline-none data-[state=active]:ring-2 data-[state=active]:ring-neutral-strong"
      :class="size === 'md' ? 'h-6 pl-1.5' : 'h-5 pl-1'"
    >
      <TagsInputItemText class="min-w-0 truncate" />
      <TagsInputItemDelete
        class="flex shrink-0 items-center justify-center rounded-sm text-neutral-subtle outline-none hover:bg-tint-strong hover:text-neutral-strong data-disabled:pointer-events-none"
        :class="size === 'md' ? 'size-5 [&>svg]:size-3.5' : 'size-4 [&>svg]:size-3'"
      >
        <d-icon-close />
      </TagsInputItemDelete>
    </TagsInputItem>
    <TagsInputInput
      :placeholder="placeholder"
      :aria-describedby="field?.describedBy"
      :aria-invalid="field?.invalid || undefined"
      v-bind="$attrs"
      class="min-w-20 flex-1 bg-transparent text-neutral-strong outline-none placeholder:text-neutral-weak disabled:cursor-not-allowed"
      :class="size === 'md' ? 'h-6 px-1.5' : 'h-5 px-1'"
      :style="{ minWidth: inputMinWidth }"
    />
  </TagsInputRoot>
</template>
