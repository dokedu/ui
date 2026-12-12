<script setup lang="ts">
// Makes the whole row clickable: an invisible button (or NavigationLink with `to`) stretched over the row, under its other
// controls. Give it an aria-label, since it has no text of its own.

import type { RouteLocationRaw } from "vue-router"

import NavigationLink from "#/navigation-link.vue"

const { to, disabled = false } = defineProps<{ to?: RouteLocationRaw; disabled?: boolean }>()
</script>

<template>
  <NavigationLink
    v-if="to !== undefined"
    :to="to"
    v-bind="{ 'data-slot': 'list-primary-action' }"
    class="absolute -inset-x-[var(--list-row-inset,0px)] -inset-y-[calc(var(--list-row-gap,0px)/2)] z-10 cursor-default rounded-lg outline-none group-first/list-row:top-0 group-last/list-row:bottom-0 disabled:cursor-not-allowed"
  >
    <slot />
  </NavigationLink>
  <button
    v-else
    type="button"
    :disabled="disabled"
    data-slot="list-primary-action"
    class="absolute -inset-x-[var(--list-row-inset,0px)] -inset-y-[calc(var(--list-row-gap,0px)/2)] z-10 cursor-default rounded-lg outline-none group-first/list-row:top-0 group-last/list-row:bottom-0 disabled:cursor-not-allowed"
  >
    <slot />
  </button>
</template>
