<script setup lang="ts">
// One section that shows and hides, on reka-ui's Collapsible. Brings no look of its own; style the trigger and content:
//   <d-collapsible v-model:open="open">
//     <d-collapsible-trigger><d-button variant="ghost">Advanced</d-button></d-collapsible-trigger>
//     <d-collapsible-content>...</d-collapsible-content>
//   </d-collapsible>

import { CollapsibleRoot } from "reka-ui"

const { disabled = false } = defineProps<{ disabled?: boolean }>()
const open = defineModel<boolean>("open", { default: false })
</script>

<template>
  <CollapsibleRoot v-model:open="open" :disabled="disabled">
    <slot :open="open" />
  </CollapsibleRoot>
</template>
