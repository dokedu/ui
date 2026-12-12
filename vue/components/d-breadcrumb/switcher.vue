<script setup lang="ts" generic="V extends string | number">
// A crumb that switches between siblings (workspaces, projects, environments): the label links to `to`, and a
// narrow chevron next to it opens a d-combobox anchored to both. Without `to`, the label itself opens it.
//   <d-breadcrumb-switcher v-model="project" to="/acme/website" :options="projects" trigger-label="Switch project">
//     <template #leading><d-avatar name="Website" shape="square" size="sm" /></template>
//     Website
//     <template #footer><d-combobox-action @select="create">New project</d-combobox-action></template>
//   </d-breadcrumb-switcher>
// The label is an ordinary d-breadcrumb-item, so a folded switcher shows in "…" as a link to `to`.

import { computed, inject, useTemplateRef } from "vue"
import type { RouteLocationRaw } from "vue-router"

import DBreadcrumbItem from "#/components/d-breadcrumb/item.vue"
import DButton from "#/components/d-button/index.vue"
import DCombobox from "#/components/d-combobox/index.vue"
import DComboboxItem from "#/components/d-combobox/item.vue"
import { breadcrumbKey } from "#/utils/breadcrumb"
import DChevronUpDown from "#icons/chevron-up-down"

type Option = { value: V; label: string; to?: RouteLocationRaw; disabled?: boolean }

const {
  modelValue,
  options = [],
  to,
  current = false,
  triggerLabel = "Switch",
  searchPlaceholder,
  emptyText,
} = defineProps<{
  /** The option that's selected now; it gets the check */
  modelValue?: V
  /** Options with `to` are links */
  options?: Option[]
  /** Where the label links. Omit to make the label open the list */
  to?: RouteLocationRaw
  current?: boolean
  /** Names the chevron button, e.g. "Switch project" */
  triggerLabel?: string
  searchPlaceholder?: string
  emptyText?: string
}>()

// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: V] }>()
const open = defineModel<boolean>("open", { default: false })
defineSlots<{
  default?: () => unknown
  leading?: () => unknown
  "option-leading"?: (props: { option: Option }) => unknown
  footer?: () => unknown
}>()

const breadcrumb = inject(breadcrumbKey, undefined)
const size = computed(() => breadcrumb?.size.value ?? "md")
// The panel lines up with the whole segment, label and chevron
const segment = useTemplateRef("segment")
// ...but grows out of the chevron, so it reads as opening from what was clicked
const originX = computed(() => {
  const chevron = segment.value?.lastElementChild
  if (!open.value || to === undefined || !segment.value || !chevron) return undefined
  const box = chevron.getBoundingClientRect()
  return box.left + box.width / 2 - segment.value.getBoundingClientRect().left
})
</script>

<template>
  <div ref="segment" class="flex min-w-0 items-center">
    <d-breadcrumb-item v-if="to !== undefined" :to="to" :current="current">
      <template v-if="$slots.leading" #leading><slot name="leading" /></template>
      <slot />
    </d-breadcrumb-item>
    <d-combobox
      v-model:open="open"
      :model-value="modelValue"
      :anchor="segment"
      align="start"
      :origin-x="originX"
      :search-placeholder="searchPlaceholder"
      :empty-text="emptyText"
      @update:model-value="emit('update:modelValue', $event)"
    >
      <template #trigger>
        <d-button v-if="to !== undefined" variant="ghost" :size="size" narrow :aria-label="triggerLabel">
          <template #leading><d-chevron-up-down /></template>
        </d-button>
        <d-breadcrumb-item v-else :current="current">
          <template v-if="$slots.leading" #leading><slot name="leading" /></template>
          <slot />
          <template #trailing><d-chevron-up-down /></template>
        </d-breadcrumb-item>
      </template>
      <d-combobox-item
        v-for="option in options"
        :key="option.value"
        :value="option.value"
        :text-value="option.label"
        :to="option.to"
        :disabled="option.disabled"
      >
        <template v-if="$slots['option-leading']" #leading><slot name="option-leading" :option="option" /></template>
        {{ option.label }}
      </d-combobox-item>
      <template v-if="$slots.footer" #footer><slot name="footer" /></template>
    </d-combobox>
  </div>
</template>
