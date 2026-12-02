<script setup lang="ts">
// The sidebar of the app shell examples. Links switch the view in place instead of navigating.
const { standalone = false } = defineProps<{ standalone?: boolean }>()
const view = defineModel<LayoutView>("view", { default: "inbox" })

const workspace = ref("acme")
const workspaces = [
  { value: "acme", label: "Acme" },
  { value: "northwind", label: "Northwind" },
  { value: "globex", label: "Globex" },
]
const searchOpen = ref(false)
const teamsOpen = ref(true)
const toast = useToast()
</script>

<template>
  <d-sidebar label="Main">
    <d-sidebar-header>
      <d-sidebar-workspace v-model="workspace" :options="workspaces">
        <template #footer>
          <d-combobox-action @select="toast.toast({ title: 'New workspace' })">
            <template #leading><d-icon-plus /></template>
            New workspace
          </d-combobox-action>
        </template>
      </d-sidebar-workspace>
      <d-command v-model:open="searchOpen" :shortcut="standalone ? 'mod+k' : undefined" title="Search">
        <template #trigger>
          <d-button variant="ghost" aria-label="Search">
            <template #leading><d-icon-search /></template>
          </d-button>
        </template>
        <d-command-input placeholder="Search or jump to…" />
        <d-command-list>
          <d-command-group heading="Pages">
            <d-command-item @select="view = 'inbox'">
              <template #leading><d-icon-inbox /></template>
              Inbox
            </d-command-item>
            <d-command-item @select="view = 'members'">
              <template #leading><d-icon-users /></template>
              Members
            </d-command-item>
            <d-command-item @select="view = 'settings'">
              <template #leading><d-icon-settings /></template>
              Settings
            </d-command-item>
          </d-command-group>
          <d-command-group heading="Actions">
            <d-command-item :keywords="['add']" @select="toast.toast({ title: 'New message' })">
              <template #leading><d-icon-pen-line /></template>
              New message
            </d-command-item>
            <d-command-item :keywords="['add', 'member']" @select="toast.toast({ title: 'Invite people' })">
              <template #leading><d-icon-user-plus /></template>
              Invite people
            </d-command-item>
          </d-command-group>
        </d-command-list>
        <d-command-empty>No results.</d-command-empty>
      </d-command>
    </d-sidebar-header>
    <d-sidebar-content>
      <d-sidebar-group>
        <d-sidebar-link :active="view === 'inbox'" :count="12" @select="view = 'inbox'">
          <template #leading><d-icon-inbox /></template>
          Inbox
        </d-sidebar-link>
        <d-sidebar-link :active="view === 'members'" @select="view = 'members'">
          <template #leading><d-icon-users /></template>
          Members
        </d-sidebar-link>
        <d-sidebar-link :active="view === 'notifications'" indicator @select="view = 'notifications'">
          <template #leading><d-icon-bell /></template>
          Notifications
        </d-sidebar-link>
      </d-sidebar-group>
      <d-sidebar-group v-model:open="teamsOpen" label="Teams" collapsible>
        <d-sidebar-link :active="view === 'design'" @select="view = 'design'">
          <template #leading><d-icon-folder /></template>
          Design
        </d-sidebar-link>
        <d-sidebar-link :active="view === 'engineering'" :count="3" @select="view = 'engineering'">
          <template #leading><d-icon-folder /></template>
          Engineering
        </d-sidebar-link>
        <d-sidebar-link :active="view === 'operations'" @select="view = 'operations'">
          <template #leading><d-icon-folder /></template>
          Operations
          <template #trailing><d-badge tone="info">New</d-badge></template>
        </d-sidebar-link>
      </d-sidebar-group>
    </d-sidebar-content>
    <d-sidebar-footer>
      <d-sidebar-link :active="view === 'settings'" @select="view = 'settings'">
        <template #leading><d-icon-settings /></template>
        Settings
      </d-sidebar-link>
      <d-dropdown>
        <d-dropdown-trigger>
          <d-sidebar-link>
            <template #leading><d-avatar name="Alex Morgan" size="sm" /></template>
            <span class="text-neutral-strong">Alex Morgan</span>
            <template #trailing><d-chevron-up-down class="text-neutral-weak" /></template>
          </d-sidebar-link>
        </d-dropdown-trigger>
        <d-dropdown-content side="top">
          <d-dropdown-label>alex@example.com</d-dropdown-label>
          <d-dropdown-item @select="toast.toast({ title: 'Profile' })">
            <template #leading><d-icon-user-circle /></template>
            Profile
          </d-dropdown-item>
          <d-dropdown-item @select="view = 'settings'">
            <template #leading><d-icon-settings /></template>
            Settings
          </d-dropdown-item>
          <d-dropdown-separator />
          <d-dropdown-item @select="toast.toast({ title: 'Signed out' })">
            <template #leading><d-icon-door-open /></template>
            Sign out
          </d-dropdown-item>
        </d-dropdown-content>
      </d-dropdown>
    </d-sidebar-footer>
  </d-sidebar>
</template>
