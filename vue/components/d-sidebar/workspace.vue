<script setup lang="ts" generic="V extends string | number">
// The current workspace in d-sidebar-header, opening a searchable list to switch to another. The trigger is a
// d-sidebar-link, so it lines up with the links below:
//   <d-sidebar-workspace v-model="workspace" :options="workspaces">
//     <template #footer><d-combobox-action @select="create">New workspace</d-combobox-action></template>
//   </d-sidebar-workspace>

import { computed } from "vue"
import type { RouteLocationRaw } from "vue-router"

import DAvatar from "#/components/d-avatar/index.vue"
import DCombobox from "#/components/d-combobox/index.vue"
import DComboboxItem from "#/components/d-combobox/item.vue"
import DSidebarLink from "#/components/d-sidebar/link.vue"
import DChevronUpDown from "#icons/chevron-up-down"

type Option = { value: V; label: string; src?: string; to?: RouteLocationRaw; disabled?: boolean }

const {
  modelValue,
  options = [],
  searchPlaceholder = "Search workspaces…",
  emptyText,
} = defineProps<{
  modelValue?: V
  /** Options with `to` are links */
  options?: Option[]
  searchPlaceholder?: string
  emptyText?: string
}>()

// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: V] }>()
const open = defineModel<boolean>("open", { default: false })
defineSlots<{ footer?: () => unknown }>()

const current = computed(() => options.find((option) => option.value === modelValue))
</script>

<template>
  <div class="flex min-w-0 flex-1">
    <d-combobox
      v-model:open="open"
      :model-value="modelValue"
      align="start"
      :search-placeholder="searchPlaceholder"
      :empty-text="emptyText"
      @update:model-value="emit('update:modelValue', $event)"
    >
      <template #trigger>
        <d-sidebar-link hug>
          <template #leading><d-avatar :name="current?.label" :src="current?.src" shape="square" size="sm" /></template>
          <span class="text-neutral-strong">{{ current?.label }}</span>
          <template #trailing><d-chevron-up-down class="text-neutral-weak" /></template>
        </d-sidebar-link>
      </template>
      <d-combobox-item
        v-for="option in options"
        :key="option.value"
        :value="option.value"
        :text-value="option.label"
        :to="option.to"
        :disabled="option.disabled"
      >
        <template #leading><d-avatar :name="option.label" :src="option.src" shape="square" size="sm" /></template>
        {{ option.label }}
      </d-combobox-item>
      <template v-if="$slots.footer" #footer><slot name="footer" /></template>
    </d-combobox>
  </div>
</template>
