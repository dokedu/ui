<script setup lang="ts">
// A raised box that groups related content, with an optional header (title, description, actions) and footer.
// `flush` drops the body padding for content that brings its own, like a list or table.
//   <d-card title="Members" description="People in this workspace">
//     <template #actions><d-button size="sm">Invite</d-button></template>
//     ...
//     <template #footer><d-button variant="solid">Save</d-button></template>
//   </d-card>

import { computed } from "vue"

const { title, description, flush = false } = defineProps<{ title?: string; description?: string; flush?: boolean }>()

const slots = defineSlots<{
  default?: () => unknown
  header?: () => unknown
  actions?: () => unknown
  footer?: () => unknown
}>()

const hasHeader = computed(() => !!(title || description || slots.header || slots.actions))
</script>

<template>
  <div class="flex min-w-0 flex-col rounded-xl material-default">
    <header
      v-if="hasHeader"
      class="flex items-start justify-between gap-3 px-4 pt-4"
      :class="flush && 'border-b border-neutral-subtle pb-3'"
    >
      <slot name="header">
        <div class="flex min-w-0 flex-col gap-0.5">
          <h3 v-if="title" class="font-medium text-neutral-strong">{{ title }}</h3>
          <p v-if="description" class="text-neutral-subtle">{{ description }}</p>
        </div>
      </slot>
      <div v-if="slots.actions" class="-my-0.5 flex shrink-0 items-center gap-2">
        <slot name="actions" />
      </div>
    </header>
    <div v-if="slots.default" class="min-w-0 flex-1" :class="!flush && (hasHeader ? 'px-4 pt-3 pb-4' : 'p-4')">
      <slot />
    </div>
    <footer
      v-if="slots.footer"
      class="flex items-center justify-end gap-2 rounded-b-xl border-t border-neutral-subtle bg-tint-subtle px-4 py-3"
    >
      <slot name="footer" />
    </footer>
  </div>
</template>
