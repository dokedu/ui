<script setup lang="ts">
// Shows and hides the sidebar of the surrounding d-app-shell, which renders one at a fixed spot of its own. The panel
// in the glyph grows and shrinks with the state.

import { computed, inject } from "vue"

import DButton from "#/components/d-button/index.vue"
import DKbd from "#/components/d-kbd/index.vue"
import DTooltip from "#/components/d-tooltip/index.vue"
import { sidebarKey } from "#/utils/sidebar"

defineOptions({ inheritAttrs: false })

const sidebar = inject(sidebarKey, undefined)
const expanded = computed(() => (sidebar?.mobile.value ? sidebar.mobileOpen.value : (sidebar?.open.value ?? false)))
</script>

<template>
  <d-tooltip v-if="sidebar" content="Toggle sidebar" side="right">
    <template #content>
      <span class="flex items-center gap-2">Toggle sidebar<d-kbd :keys="['mod', 'b']" size="sm" /></span>
    </template>
    <d-button
      v-bind="$attrs"
      variant="ghost"
      aria-label="Toggle sidebar"
      :aria-expanded="expanded"
      @click="sidebar.toggle()"
    >
      <template #leading>
        <svg
          xmlns="http://www.w3.org/2000/svg"
          width="18"
          height="18"
          viewBox="0 0 18 18"
          fill="none"
          focusable="false"
          aria-hidden="true"
        >
          <rect x="1.75" y="3.75" width="14.5" height="10.5" rx="3" stroke="currentColor" stroke-width="1.5" />
          <rect
            x="4.25"
            y="6.25"
            height="5.5"
            rx="1"
            fill="currentColor"
            class="transition-[width] duration-160 ease-[cubic-bezier(0.32,0.72,0,1)] motion-reduce:transition-none"
            :style="{ width: expanded ? '4.5px' : '1.5px' }"
          />
        </svg>
      </template>
    </d-button>
  </d-tooltip>
</template>
