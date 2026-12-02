<script setup lang="ts">
import { AccordionItem } from "reka-ui"

const { value, disabled = false } = defineProps<{ value: string; disabled?: boolean }>()
</script>

<template>
  <AccordionItem :value="value" :disabled="disabled" class="border-b border-neutral-subtle last:border-b-0">
    <slot />
  </AccordionItem>
</template>
