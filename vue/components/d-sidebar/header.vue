<script setup lang="ts">
// The sidebar's top row, as tall as d-content-shell's header, e.g. a d-sidebar-workspace and a search button. Inside a
// d-app-shell it leaves room on the right for the shell's sidebar trigger, and lines up with the content header in
// either variant.

import { inject } from "vue"

import { sidebarKey } from "#/utils/sidebar"

const shell = inject(sidebarKey, undefined)
</script>

<template>
  <div
    class="flex h-12 shrink-0 items-center gap-1 pl-2 in-data-sidebar-drawer:mt-0"
    :class="[
      shell?.variant.value !== 'flat' && 'mt-1.5',
      shell?.collapsible.value ? 'pr-11 in-data-sidebar-drawer:pr-2' : 'pr-2',
    ]"
  >
    <slot />
  </div>
</template>
