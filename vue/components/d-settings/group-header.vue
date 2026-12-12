<script setup lang="ts">
// The top row of a d-settings-group: a title and description that name the group, #actions at the end (an add
// button, a filter). The line under it runs edge to edge.
//   <d-settings-group-header title="Members" description="People with access to this workspace.">
//     <template #actions><d-button size="sm">Invite</d-button></template>
//   </d-settings-group-header>

import { inject, onMounted, onBeforeUnmount, useId } from "vue"

import { settingsGroupKey } from "#/utils/settings"

const { title, description, level = 3 } = defineProps<{ title: string; description?: string; level?: 2 | 3 | 4 }>()
const slots = defineSlots<{ default?: () => unknown; actions?: () => unknown }>()

const id = useId()
const groupTitle = inject(settingsGroupKey, undefined)
onMounted(() => groupTitle && (groupTitle.value = id))
onBeforeUnmount(() => groupTitle && (groupTitle.value = undefined))
</script>

<template>
  <div data-slot="settings-group-header" class="flex min-w-0 items-center gap-3 px-4 py-3 select-none">
    <div class="flex min-w-0 flex-1 flex-col gap-0.5 text-sm">
      <component :is="`h${level}`" :id="id" class="font-medium text-neutral-strong">{{ title }}</component>
      <div v-if="description || slots.default" class="text-pretty text-neutral-subtle">
        <slot>{{ description }}</slot>
      </div>
    </div>
    <div v-if="slots.actions" class="-my-0.5 flex shrink-0 items-center gap-2"><slot name="actions" /></div>
  </div>
</template>
