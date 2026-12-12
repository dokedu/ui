<script setup lang="ts">
// A menu of actions on right-click (or long press) over an area, on reka-ui's ContextMenu. Its items look like
// d-dropdown's.
//   <d-context-menu>
//     <d-context-menu-trigger><div class="...">Right-click here</div></d-context-menu-trigger>
//     <d-context-menu-content>
//       <d-context-menu-item @select="rename">Rename</d-context-menu-item>
//       <d-context-menu-separator />
//       <d-context-menu-item tone="danger" @select="remove">Delete</d-context-menu-item>
//     </d-context-menu-content>
//   </d-context-menu>

import { ContextMenuRoot } from "reka-ui"

const { modal = true } = defineProps<{ modal?: boolean }>()
const emit = defineEmits<{ "update:open": [open: boolean] }>()
</script>

<template>
  <ContextMenuRoot :modal="modal" @update:open="emit('update:open', $event)">
    <slot />
  </ContextMenuRoot>
</template>
