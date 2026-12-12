<script setup lang="ts">
// A menu of actions behind a button, on reka-ui's DropdownMenu (keyboard, typeahead, focus return):
//   <d-dropdown>
//     <d-dropdown-trigger><d-button>Options</d-button></d-dropdown-trigger>
//     <d-dropdown-content>
//       <d-dropdown-item @select="rename">Rename</d-dropdown-item>
//       <d-dropdown-separator />
//       <d-dropdown-item tone="danger" @select="remove">Delete</d-dropdown-item>
//     </d-dropdown-content>
//   </d-dropdown>

import { DropdownMenuRoot } from "reka-ui"

const { modal = true } = defineProps<{ modal?: boolean }>()
const open = defineModel<boolean>("open", { default: false })
</script>

<template>
  <DropdownMenuRoot v-model:open="open" :modal="modal">
    <slot />
  </DropdownMenuRoot>
</template>
