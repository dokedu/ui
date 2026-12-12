<script setup lang="ts">
// A modal window over a dimmed page, on reka-ui's Dialog (focus trap, Escape and outside click close it, focus
// returns to the trigger):
//   <d-dialog v-model:open="open">
//     <d-dialog-trigger><d-button>Rename</d-button></d-dialog-trigger>
//     <d-dialog-content title="Rename workspace" description="Everyone in the workspace sees the new name.">
//       <d-field label="Name"><d-input v-model="name" /></d-field>
//       <d-dialog-footer>
//         <d-dialog-close><d-button>Cancel</d-button></d-dialog-close>
//         <d-button variant="solid" @click="save">Save</d-button>
//       </d-dialog-footer>
//     </d-dialog-content>
//   </d-dialog>

import { DialogRoot } from "reka-ui"
import { provide } from "vue"

import { useDialogStack, dialogNestedKey } from "#/composables/use-dialog-stack"

const { modal = true } = defineProps<{ modal?: boolean }>()
const open = defineModel<boolean>("open", { default: false })

const { nested } = useDialogStack(open)
provide(dialogNestedKey, nested)
</script>

<template>
  <DialogRoot v-model:open="open" :modal="modal">
    <slot />
  </DialogRoot>
</template>
