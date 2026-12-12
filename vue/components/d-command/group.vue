<script setup lang="ts">
// A labelled group of d-command items; it hides while none of its items match the search

import { ListboxGroup, ListboxGroupLabel } from "reka-ui"
import { computed, reactive, provide } from "vue"

import { commandGroupKey } from "#/utils/command"

const { heading } = defineProps<{ heading?: string }>()
defineSlots<{ default?: () => unknown }>()

const matches = reactive(new Map<symbol, boolean>())
provide(commandGroupKey, matches)
const visible = computed(() => [...matches.values()].some(Boolean))
</script>

<template>
  <ListboxGroup v-show="visible" class="not-first:mt-1">
    <ListboxGroupLabel v-if="heading" class="px-2.5 pt-1.5 pb-1 text-xs text-neutral-weak select-none">
      {{ heading }}
    </ListboxGroupLabel>
    <slot />
  </ListboxGroup>
</template>
