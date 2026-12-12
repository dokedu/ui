<script setup lang="ts">
// The search field inside d-combobox's panel. reka-ui clears the filter on close; this keeps it until the panel is gone.

import { ComboboxInput, injectComboboxRootContext } from "reka-ui"
import { ref, watch } from "vue"

const { placeholder } = defineProps<{ placeholder?: string }>()

const search = ref("")
const root = injectComboboxRootContext()
watch(root.open, (open) => {
  if (!open) root.filterSearch.value = search.value
})
</script>

<template>
  <ComboboxInput
    v-model="search"
    v-bind="{ placeholder }"
    class="h-full w-full min-w-0 bg-transparent text-neutral-strong outline-none placeholder:text-neutral-weak"
  />
</template>
