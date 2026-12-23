<script setup lang="ts">
// Switch appearance without changing either assigned theme.
const { appearance, switchMode, modes } = inject(kitchenThemeKey)!
const { open, itemEvents, clear } = useThemePreview()
const route = useRoute()
function manage() {
  if (route.path === "/colors") kitchenViewport.value?.scrollTo({ top: 0 })
}
</script>
<template>
  <d-dropdown v-model:open="open">
    <d-dropdown-trigger>
      <d-button aria-label="Switch theme">
        <template #leading><k-theme-sample /></template>
        <span class="hidden sm:block">Theme</span>
      </d-button>
    </d-dropdown-trigger>
    <d-dropdown-content align="end">
      <d-dropdown-checkbox-item
        v-for="option in modes"
        :key="option.value"
        :model-value="appearance === option.value"
        v-bind="itemEvents(option.colors)"
        @select="switchMode(option.value)"
      >
        <span class="flex items-center gap-2"><k-theme-sample :colors="option.colors" />{{ option.label }}</span>
      </d-dropdown-checkbox-item>
      <d-dropdown-separator />
      <d-dropdown-item to="/colors" v-bind="{ onPointerenter: clear, onFocus: clear }" @select="manage">
        <template #leading><d-icon-settings /></template>
        Manage themes…
      </d-dropdown-item>
    </d-dropdown-content>
  </d-dropdown>
</template>
