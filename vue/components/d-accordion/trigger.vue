<script setup lang="ts">
import { AccordionHeader, AccordionTrigger } from "reka-ui"

import DChevronDown from "#icons/chevron-down"

defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()
</script>

<template>
  <AccordionHeader class="flex">
    <AccordionTrigger
      class="group/trigger flex min-h-10 flex-1 cursor-default items-center gap-2 rounded-lg py-2 text-left text-sm font-medium text-neutral-strong outline-none select-none focus-visible:ring-2 focus-visible:ring-focus data-disabled:cursor-not-allowed data-disabled:opacity-40"
    >
      <span v-if="$slots.leading" class="flex shrink-0 items-center text-neutral-subtle [&>svg]:size-4">
        <slot name="leading" />
      </span>
      <span class="min-w-0 flex-1"><slot /></span>
      <span v-if="$slots.trailing" class="flex shrink-0 items-center font-normal text-neutral-subtle">
        <slot name="trailing" />
      </span>
      <d-chevron-down
        class="size-4 shrink-0 text-neutral-weak transition-transform duration-200 group-data-[state=open]/trigger:rotate-180 motion-reduce:transition-none"
      />
    </AccordionTrigger>
  </AccordionHeader>
</template>
