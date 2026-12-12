<script setup lang="ts">
// The search field at the top of d-command. It filters the items and moves the highlight with the arrow keys.

import { ListboxFilter } from "reka-ui"
import { inject } from "vue"

import { commandKey } from "#/utils/command"
import DIconSearch from "#icons/search"

const { placeholder = "Search…" } = defineProps<{ placeholder?: string }>()
defineSlots<{ leading?: () => unknown }>()

const command = inject(commandKey)!
</script>

<template>
  <div class="shrink-0 border-b border-neutral-subtle p-1">
    <div class="flex h-10 items-center gap-2 pl-2">
      <span class="flex shrink-0 items-center text-neutral-weak [&>svg]:size-4">
        <slot name="leading"><d-icon-search /></slot>
      </span>
      <ListboxFilter
        v-model="command.search.value"
        role="combobox"
        aria-expanded="true"
        aria-autocomplete="list"
        :aria-controls="command.listId"
        :aria-label="placeholder"
        v-bind="{ placeholder, autocomplete: 'off', spellcheck: false }"
        class="h-full w-full min-w-0 bg-transparent text-base text-neutral-strong outline-none placeholder:text-neutral-weak sm:text-sm"
      />
    </div>
  </div>
</template>
