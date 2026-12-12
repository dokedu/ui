<script setup lang="ts">
// A panel that slides in from the edge of the screen, for details and longer forms beside the page. It's a reka-ui
// Dialog, so it traps focus and closes on Escape or an outside click.
//   <d-drawer v-model:open="open">
//     <d-drawer-trigger><d-button>Details</d-button></d-drawer-trigger>
//     <d-drawer-content title="Team settings" description="Changes apply to everyone on the team.">
//       ...
//       <d-drawer-footer>
//         <d-drawer-close><d-button>Cancel</d-button></d-drawer-close>
//         <d-button variant="solid" @click="save">Save</d-button>
//       </d-drawer-footer>
//     </d-drawer-content>
//   </d-drawer>

import { DialogRoot } from "reka-ui"

const { modal = true } = defineProps<{ modal?: boolean }>()
const open = defineModel<boolean>("open", { default: false })
</script>

<template>
  <DialogRoot v-model:open="open" :modal="modal">
    <slot />
  </DialogRoot>
</template>
