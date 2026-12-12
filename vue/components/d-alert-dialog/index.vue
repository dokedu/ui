<script setup lang="ts">
// Asks to confirm a consequential action, on reka-ui's AlertDialog: it closes through its buttons or Escape, never on
// an outside click.
//   <d-alert-dialog>
//     <d-alert-dialog-trigger><d-button tone="danger">Delete</d-button></d-alert-dialog-trigger>
//     <d-alert-dialog-content title="Delete workspace?" description="This can't be undone.">
//       <d-alert-dialog-footer>
//         <d-alert-dialog-cancel><d-button>Cancel</d-button></d-alert-dialog-cancel>
//         <d-alert-dialog-action>
//           <d-button variant="solid" tone="danger" @click="remove">Delete</d-button>
//         </d-alert-dialog-action>
//       </d-alert-dialog-footer>
//     </d-alert-dialog-content>
//   </d-alert-dialog>

import { AlertDialogRoot } from "reka-ui"
import { provide } from "vue"

import { useDialogStack, dialogNestedKey } from "#/composables/use-dialog-stack"

const open = defineModel<boolean>("open", { default: false })

const { nested } = useDialogStack(open)
provide(dialogNestedKey, nested)
</script>

<template>
  <AlertDialogRoot v-model:open="open">
    <slot />
  </AlertDialogRoot>
</template>
