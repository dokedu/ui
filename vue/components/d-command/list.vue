<script setup lang="ts">
// The scrolling list of d-command's groups and items; put d-command-empty right after it

import { ListboxContent } from "reka-ui"
import { computed, inject } from "vue"

import { commandKey } from "#/utils/command"

defineSlots<{ default?: () => unknown }>()

const command = inject(commandKey)!
const anyMatch = computed(() => [...command.matches.values()].some(Boolean))
</script>

<template>
  <ListboxContent
    v-show="anyMatch"
    :id="command.listId"
    class="max-h-80 min-h-0 flex-1 overflow-y-auto overscroll-contain scroll-py-1 p-1 outline-none"
  >
    <slot />
  </ListboxContent>
</template>
