<script setup lang="ts">
// What a list or page shows when there's nothing in it yet: an icon, what's missing, and the action that fills it.
//   <d-empty-state title="No messages" description="New messages show up here.">
//     <template #icon><d-icon-inbox /></template>
//     <template #actions><d-button variant="solid">Compose</d-button></template>
//   </d-empty-state>

import DToneIcon from "#/components/d-tone-icon/index.vue"

const {
  title,
  description,
  align = "center",
} = defineProps<{ title: string; description?: string; align?: "center" | "start" }>()

const slots = defineSlots<{ default?: () => unknown; icon?: () => unknown; actions?: () => unknown }>()
</script>

<template>
  <div
    class="flex w-full max-w-sm flex-col gap-5 text-pretty"
    :class="align === 'center' ? 'mx-auto items-center text-center' : 'items-start'"
  >
    <div class="flex flex-col gap-3" :class="align === 'center' ? 'items-center' : 'items-start'">
      <d-tone-icon v-if="slots.icon" variant="outline" size="lg"><slot name="icon" /></d-tone-icon>
      <div class="flex flex-col gap-1">
        <h3 class="text-base font-medium text-neutral-strong">{{ title }}</h3>
        <div v-if="slots.default || description" class="text-neutral-subtle">
          <slot>{{ description }}</slot>
        </div>
      </div>
    </div>
    <div v-if="slots.actions" class="flex flex-wrap items-center gap-2">
      <slot name="actions" />
    </div>
  </div>
</template>
