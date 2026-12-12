<script setup lang="ts">
// Switches between panels in place, on reka-ui's Tabs (arrow keys, roving focus):
//   <d-tabs v-model="tab">
//     <d-tabs-list>
//       <d-tabs-trigger value="members">Members</d-tabs-trigger>
//       <d-tabs-trigger value="settings">Settings</d-tabs-trigger>
//     </d-tabs-list>
//     <d-tabs-content value="members">...</d-tabs-content>
//     <d-tabs-content value="settings">...</d-tabs-content>
//   </d-tabs>

import { TabsRoot } from "reka-ui"

const {
  modelValue,
  defaultValue,
  activationMode = "automatic",
} = defineProps<{
  modelValue?: string
  defaultValue?: string
  /** `manual` waits for Enter or a click instead of switching on focus, for panels that are slow to render */
  activationMode?: "automatic" | "manual"
}>()
// Not defineModel: its update event would include undefined, so `v-model="ref('members')"` wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: string] }>()
</script>

<template>
  <TabsRoot
    :model-value="modelValue"
    @update:model-value="emit('update:modelValue', String($event))"
    :default-value="defaultValue"
    :activation-mode="activationMode"
    class="flex flex-col gap-3"
  >
    <slot />
  </TabsRoot>
</template>
