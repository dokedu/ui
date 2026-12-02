<script setup lang="ts">
// The sidebar while the example app is in settings: back to the app, then the settings pages in groups
const view = defineModel<LayoutView>("view", { default: "settings" })
</script>

<template>
  <d-sidebar label="Settings">
    <d-sidebar-header>
      <d-sidebar-link @select="view = 'inbox'">
        <template #leading><d-chevron-left /></template>
        Back to app
      </d-sidebar-link>
    </d-sidebar-header>
    <d-sidebar-content>
      <d-sidebar-group label="Workspace">
        <d-sidebar-link :active="view === 'settings'" @select="view = 'settings'">
          <template #leading><d-icon-settings /></template>
          General
        </d-sidebar-link>
        <d-sidebar-link :active="view === 'settings-members'" @select="view = 'settings-members'">
          <template #leading><d-icon-users /></template>
          Members
        </d-sidebar-link>
        <d-sidebar-link :active="view === 'settings-billing'" @select="view = 'settings-billing'">
          <template #leading><d-icon-credit-card /></template>
          Billing
        </d-sidebar-link>
      </d-sidebar-group>
      <d-sidebar-group label="Account">
        <d-sidebar-link :active="view === 'settings-profile'" @select="view = 'settings-profile'">
          <template #leading><d-icon-user-circle /></template>
          Profile
        </d-sidebar-link>
        <d-sidebar-link :active="view === 'settings-notifications'" @select="view = 'settings-notifications'">
          <template #leading><d-icon-bell /></template>
          Notifications
        </d-sidebar-link>
      </d-sidebar-group>
    </d-sidebar-content>
  </d-sidebar>
</template>
