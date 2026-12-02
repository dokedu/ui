<script setup lang="ts">
const teamsOpen = ref(true)
const inPlace = ref(false)
const workspace = ref("acme")
const workspaces = [
  { value: "acme", label: "Acme" },
  { value: "northwind", label: "Northwind" },
  { value: "globex", label: "Globex" },
]
const { groups } = useKitchen()
const pages = computed(() => groups.value.flatMap((group) => group.pages))
</script>

<template>
  <k-page title="Sidebar" description="The app's main navigation.">
    <k-section frame>
      <k-layout shortcut />
    </k-section>

    <k-section title="Workspace switcher">
      <div class="w-64">
        <d-sidebar-workspace v-model="workspace" :options="workspaces">
          <template #footer>
            <d-combobox-action>
              <template #leading><d-icon-plus /></template>
              New workspace
            </d-combobox-action>
          </template>
        </d-sidebar-workspace>
      </div>
    </k-section>

    <k-section title="Links">
      <div class="w-60">
        <d-sidebar-group>
          <d-sidebar-link to="/sidebar">
            <template #leading><d-icon-star /></template>
            Current page
          </d-sidebar-link>
          <d-sidebar-link :count="12">
            <template #leading><d-icon-inbox /></template>
            With a count
          </d-sidebar-link>
          <d-sidebar-link indicator>
            <template #leading><d-icon-bell /></template>
            With a dot
          </d-sidebar-link>
          <d-sidebar-link>
            <template #leading><d-icon-folder /></template>
            With a badge
            <template #trailing><d-badge tone="info">New</d-badge></template>
          </d-sidebar-link>
          <d-sidebar-link>Without an icon</d-sidebar-link>
          <d-sidebar-link :active="inPlace" @select="inPlace = !inPlace">
            <template #leading><d-icon-sidebar /></template>
            Without a route
          </d-sidebar-link>
          <d-sidebar-link active>
            <template #leading><d-icon-settings /></template>
            Forced active
          </d-sidebar-link>
        </d-sidebar-group>
      </div>
    </k-section>

    <k-section title="Groups" frame="sm">
      <d-sidebar label="Groups" bordered>
        <d-sidebar-content>
          <d-sidebar-group v-model:open="teamsOpen" label="Teams" collapsible>
            <d-sidebar-link>
              <template #leading><d-icon-users /></template>
              Design
            </d-sidebar-link>
            <d-sidebar-link :count="3">
              <template #leading><d-icon-users /></template>
              Engineering
            </d-sidebar-link>
          </d-sidebar-group>
          <d-sidebar-group label="Projects">
            <d-sidebar-link>
              <template #leading><d-icon-folder /></template>
              Website
            </d-sidebar-link>
            <d-sidebar-link>
              <template #leading><d-icon-folder /></template>
              Mobile app
            </d-sidebar-link>
          </d-sidebar-group>
        </d-sidebar-content>
      </d-sidebar>
    </k-section>

    <k-section title="Overflowing content" frame="sm">
      <d-sidebar label="Pages" bordered>
        <d-sidebar-header>
          <d-sidebar-workspace v-model="workspace" :options="workspaces" />
        </d-sidebar-header>
        <d-sidebar-content>
          <d-sidebar-group label="Pages">
            <d-sidebar-link v-for="page in pages" :key="page.path">{{ page.title }}</d-sidebar-link>
          </d-sidebar-group>
        </d-sidebar-content>
        <d-sidebar-footer>
          <d-sidebar-link>
            <template #leading><d-icon-settings /></template>
            Settings
          </d-sidebar-link>
        </d-sidebar-footer>
      </d-sidebar>
    </k-section>
  </k-page>
</template>
