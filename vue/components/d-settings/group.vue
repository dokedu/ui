<script setup lang="ts">
// A card of settings: d-settings-row, a d-list, anything stacked, with a hairline between each. `separator="inset"`
// keeps the lines clear of the edges like the row text, `full` runs them edge to edge. An optional
// d-settings-group-header on top names the group.
//   <d-settings-group>
//     <d-settings-group-header title="Notifications" />
//     <d-settings-row title="Email" description="A summary every morning.">
//       <template #control><d-switch v-model="email" /></template>
//     </d-settings-row>
//   </d-settings-group>

import { ref, provide } from "vue"

import { settingsGroupKey } from "#/utils/settings"

const { separator = "inset" } = defineProps<{ separator?: "inset" | "full" }>()

const titleId = ref<string>()
provide(settingsGroupKey, titleId)
</script>

<template>
  <div
    role="group"
    data-slot="settings-group"
    :aria-labelledby="titleId"
    class="flex w-full min-w-0 flex-col rounded-xl material-default *:relative [&>*+*]:before:pointer-events-none [&>*+*]:before:absolute [&>*+*]:before:inset-x-(--settings-separator-inset) [&>*+*]:before:top-0 [&>*+*]:before:border-t [&>*+*]:before:border-neutral-subtle [&>[data-slot=list]]:py-1 [&>[data-slot=settings-group-header]+*]:before:inset-x-0"
    :class="separator === 'inset' ? '[--settings-separator-inset:--spacing(4)]' : '[--settings-separator-inset:0px]'"
  >
    <slot />
  </div>
</template>
