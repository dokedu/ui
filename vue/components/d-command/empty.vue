<script setup lang="ts">
// Shown after d-command-list while nothing matches the search

import { computed, inject } from "vue"

import { commandKey } from "#/utils/command"

defineSlots<{ default?: () => unknown }>()

const command = inject(commandKey)!
const empty = computed(() => ![...command.matches.values()].some(Boolean))
</script>

<template>
  <div role="status">
    <p v-if="empty" class="px-3 py-8 text-center text-neutral-subtle select-none">
      <slot>No results found.</slot>
    </p>
  </div>
</template>
