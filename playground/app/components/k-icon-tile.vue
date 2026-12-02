<script setup lang="ts">
// One icon on the icons page: clicking selects it for the copy bar, Enter on a selected tile copies its tag. The page's
// single tooltip shows the name.
import type { Component } from "vue"

const { tag, icon, selected = false } = defineProps<{ tag: string; icon: Component; selected?: boolean }>()
const emit = defineEmits<{ select: []; copy: [] }>()
</script>

<template>
  <d-hover full-width :active="selected">
    <button
      type="button"
      class="flex size-14 items-center justify-center text-neutral-strong outline-none"
      :aria-label="tag"
      :aria-pressed="selected"
      @click="emit('select')"
      @keydown.enter.prevent="selected ? emit('copy') : emit('select')"
    >
      <component :is="icon" aria-hidden="true" />
    </button>
  </d-hover>
</template>
