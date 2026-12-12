<script setup lang="ts">
// A settings page's title and description, inset like the content of d-settings-row so text lines up down the page.
// It takes no buttons: page actions (Save, Create, ...) go in d-content-shell's #actions, next to the breadcrumb.
//   <d-settings-header title="General" description="How the workspace looks to its members." />

import { inject } from "vue"

import { settingsSectionKey } from "#/utils/settings"

const { title, description, level = 1 } = defineProps<{ title: string; description?: string; level?: 1 | 2 | 3 }>()
const slots = defineSlots<{ default?: () => unknown }>()

const sectionId = inject(settingsSectionKey, undefined)
</script>

<template>
  <header data-slot="settings-header" class="flex min-w-0 px-4">
    <div class="flex min-w-60 flex-1 flex-col gap-1">
      <component
        :is="`h${level}`"
        :id="sectionId"
        class="font-medium text-balance text-neutral-strong"
        :class="level === 1 ? 'text-lg' : 'text-base'"
      >
        {{ title }}
      </component>
      <div v-if="description || slots.default" class="text-sm text-pretty text-neutral-subtle">
        <slot>{{ description }}</slot>
      </div>
    </div>
  </header>
</template>
