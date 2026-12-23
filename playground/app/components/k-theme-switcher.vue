<script setup lang="ts">
const { selected, choose, quickOptions } = inject(kitchenThemeKey)!
const { open, itemEvents, highlight, clear } = useThemePreview()
const route = useRoute()
function manage() {
  if (route.path === "/colors") kitchenViewport.value?.scrollTo({ top: 0 })
}
</script>
<template>
  <d-combobox
    v-model:open="open"
    @highlight="highlight(quickOptions.find((option) => option.value === $event)?.colors)"
    :model-value="selected"
    @update:model-value="choose"
    align="end"
    content-class="min-w-64"
    search-placeholder="Search themes…"
    empty-text="No themes found"
  >
    <template #trigger>
      <d-button aria-label="Switch theme">
        <template #leading><k-theme-sample /></template>
        <span class="hidden sm:block">Theme</span>
      </d-button>
    </template>
    <d-combobox-item
      v-for="option in quickOptions"
      :key="option.value"
      :value="option.value"
      :text-value="option.label"
      v-bind="itemEvents(option.colors)"
    >
      <span class="flex items-center gap-2">
        <k-theme-sample :colors="option.colors" />
        <span class="truncate">{{ option.label }}</span>
      </span>
    </d-combobox-item>
    <template #footer>
      <d-combobox-action to="/colors" v-bind="{ onPointerenter: clear }" @select="manage">
        <template #leading><d-icon-settings /></template>
        Manage themes…
      </d-combobox-action>
    </template>
  </d-combobox>
</template>
