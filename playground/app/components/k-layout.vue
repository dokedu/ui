<script setup lang="ts">
// One app for the app shell examples, starting at `initial`. The sidebar switches views in place, so the page stays.
// In settings the sidebar turns into the settings navigation.
const {
  initial = "inbox",
  standalone = false,
  shortcut = false,
  variant = "inset",
  resizable = false,
} = defineProps<{
  initial?: LayoutView
  /** Full screen: the search answers ⌘K too */
  standalone?: boolean
  /** ⌘B toggles this example's sidebar; one example per page */
  shortcut?: boolean
  variant?: "inset" | "flat"
  /** The sidebar's edge can be dragged */
  resizable?: boolean
}>()

const view = ref<LayoutView>(initial)
</script>

<template>
  <d-app-shell
    :shortcut="shortcut || standalone"
    :collapsible="!isLayoutSettings(view)"
    :variant="variant"
    :resizable="resizable"
  >
    <template #sidebar>
      <k-layout-settings-sidebar v-if="isLayoutSettings(view)" v-model:view="view" />
      <k-layout-sidebar v-else v-model:view="view" :standalone="standalone" />
    </template>
    <k-layout-settings v-if="isLayoutSettings(view)" :page="view" />
    <k-layout-members v-else-if="view === 'members'" />
    <k-layout-inbox v-else v-model:view="view" />
  </d-app-shell>
</template>
