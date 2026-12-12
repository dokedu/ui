<script setup lang="ts">
// A titled part of a settings page: its heading over one or more d-settings-group, named by that heading.
//   <d-settings-section title="Danger zone" description="Changes here can't be undone.">
//     <d-settings-group>...</d-settings-group>
//   </d-settings-section>
// Like d-settings-header, it takes no buttons: section-level actions go in a row's #control.

import { provide, useId } from "vue"

import DSettingsHeader from "#/components/d-settings/header.vue"
import { settingsSectionKey } from "#/utils/settings"

const { title, description, level = 2 } = defineProps<{ title: string; description?: string; level?: 2 | 3 }>()
defineSlots<{ default?: () => unknown }>()

const id = useId()
provide(settingsSectionKey, id)
</script>

<template>
  <section data-slot="settings-section" :aria-labelledby="id" class="flex min-w-0 flex-col gap-4">
    <d-settings-header :title="title" :description="description" :level="level" />
    <slot />
  </section>
</template>
