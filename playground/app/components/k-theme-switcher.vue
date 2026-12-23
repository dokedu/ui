<script setup lang="ts">
// The header and drawer use icons; the Overview example shows the same choices as text.
import { DIconMonitor, DIconMoon, DIconSun } from "#components"
const { labels = false } = defineProps<{ labels?: boolean }>()
const { appearance, switchMode } = inject(kitchenThemeKey)!
const modes = [
  { value: "auto", label: "Auto", icon: DIconMonitor },
  { value: "light", label: "Light", icon: DIconSun },
  { value: "dark", label: "Dark", icon: DIconMoon },
] as const
function select(value: string) {
  if (value === "auto" || value === "light" || value === "dark") switchMode(value)
}
</script>

<template>
  <d-segmented :model-value="appearance" :aria-label="labels ? 'Theme' : 'Color theme'" @update:model-value="select">
    <d-segmented-item v-for="mode in modes" :key="mode.value" :value="mode.value" :aria-label="mode.label">
      <template v-if="!labels" #leading><component :is="mode.icon" /></template>
      <template v-if="labels" #default>{{ mode.label }}</template>
    </d-segmented-item>
  </d-segmented>
</template>
