<script setup lang="ts">
// A set of links under an optional label. `collapsible` turns the label into a toggle; it starts open.

import DCollapsibleContent from "#/components/d-collapsible/content.vue"
import DCollapsible from "#/components/d-collapsible/index.vue"
import DCollapsibleTrigger from "#/components/d-collapsible/trigger.vue"
import DSidebarGroupLabel from "#/components/d-sidebar/group-label.vue"
import DChevronDown from "#icons/chevron-down"

const { label, collapsible = false } = defineProps<{ label?: string; collapsible?: boolean }>()
const open = defineModel<boolean>("open", { default: true })
</script>

<template>
  <d-collapsible v-if="collapsible" v-model:open="open" class="flex min-w-0 flex-col p-2">
    <d-collapsible-trigger>
      <button
        type="button"
        class="group/label flex h-7.5 w-full shrink-0 cursor-default items-center gap-1 rounded-lg px-2.5 text-left text-sm text-neutral-subtle outline-none select-none hover:text-neutral-strong focus-visible:ring-2 focus-visible:ring-focus"
      >
        <span class="min-w-0 truncate">{{ label }}</span>
        <d-chevron-down
          class="size-4 shrink-0 -rotate-90 transition-transform duration-150 group-data-[state=open]/label:rotate-0 motion-reduce:transition-none"
        />
      </button>
    </d-collapsible-trigger>
    <d-collapsible-content>
      <div class="flex flex-col gap-px pt-px"><slot /></div>
    </d-collapsible-content>
  </d-collapsible>
  <div v-else role="group" :aria-label="label" class="flex min-w-0 flex-col gap-px p-2">
    <d-sidebar-group-label v-if="label" aria-hidden="true">{{ label }}</d-sidebar-group-label>
    <slot />
  </div>
</template>
