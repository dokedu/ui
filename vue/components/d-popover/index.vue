<script setup lang="ts">
// A floating panel next to its trigger for small forms, filters and details, on reka-ui's Popover (closes on Escape
// or an outside click, focus returns to the trigger):
//   <d-popover>
//     <d-popover-trigger><d-button>Filter</d-button></d-popover-trigger>
//     <d-popover-content class="w-72">
//       ...
//       <d-popover-close><d-button size="sm">Done</d-button></d-popover-close>
//     </d-popover-content>
//   </d-popover>

import { PopoverRoot } from "reka-ui"

const { modal = false } = defineProps<{ modal?: boolean }>()
const open = defineModel<boolean>("open", { default: false })
</script>

<template>
  <PopoverRoot v-model:open="open" :modal="modal">
    <slot />
  </PopoverRoot>
</template>
