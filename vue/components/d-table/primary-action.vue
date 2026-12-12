<script setup lang="ts">
// Makes the whole row clickable: an invisible button (or NavigationLink with `to`) stretched over the row, under its other
// controls. Put it in any cell but a sticky one, and give it an aria-label, since it has no text of its own.

import type { RouteLocationRaw } from "vue-router"

import NavigationLink from "#/navigation-link.vue"

const { to, disabled = false } = defineProps<{ to?: RouteLocationRaw; disabled?: boolean }>()
</script>

<template>
  <NavigationLink
    v-if="to !== undefined"
    :to="to"
    v-bind="{ 'data-slot': 'table-primary-action' }"
    class="absolute inset-0 z-10 cursor-default rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-focus focus-visible:ring-inset"
  >
    <slot />
  </NavigationLink>
  <button
    v-else
    type="button"
    :disabled="disabled"
    data-slot="table-primary-action"
    class="absolute inset-0 z-10 cursor-default rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-focus focus-visible:ring-inset disabled:cursor-not-allowed"
  >
    <slot />
  </button>
</template>
