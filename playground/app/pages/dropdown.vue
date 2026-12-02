<script setup lang="ts">
const columns = reactive({ role: true, status: true, joined: false })
</script>

<template>
  <k-page title="Dropdown" description="A menu of actions behind a button.">
    <k-section>
      <d-dropdown>
        <d-dropdown-trigger>
          <d-button>
            Options
            <template #trailing><d-chevron-down /></template>
          </d-button>
        </d-dropdown-trigger>
        <d-dropdown-content>
          <d-dropdown-label>Workspace</d-dropdown-label>
          <d-dropdown-item>
            <template #leading><d-icon-settings /></template>
            Rename
          </d-dropdown-item>
          <d-dropdown-item>
            <template #leading><d-icon-users /></template>
            Invite people
            <template #trailing><d-kbd size="sm" :keys="['mod', 'i']" /></template>
          </d-dropdown-item>
          <d-dropdown-item disabled>
            <template #leading><d-icon-archive /></template>
            Archive
          </d-dropdown-item>
          <d-dropdown-separator />
          <d-dropdown-item tone="danger">
            <template #leading><d-icon-trash /></template>
            Delete
          </d-dropdown-item>
        </d-dropdown-content>
      </d-dropdown>
    </k-section>

    <k-section title="Checkbox items">
      <d-dropdown>
        <d-dropdown-trigger>
          <d-button>
            <template #leading><d-icon-columns-3 /></template>
            Columns
          </d-button>
        </d-dropdown-trigger>
        <d-dropdown-content>
          <d-dropdown-label>Show columns</d-dropdown-label>
          <d-dropdown-checkbox-item disabled :model-value="true">Name</d-dropdown-checkbox-item>
          <d-dropdown-checkbox-item
            v-for="(_, column) in columns"
            :key="column"
            v-model="columns[column]"
            @select="$event.preventDefault()"
          >
            {{ kitchenLabel(column) }}
          </d-dropdown-checkbox-item>
        </d-dropdown-content>
      </d-dropdown>
    </k-section>

    <k-section title="Icon trigger">
      <d-dropdown>
        <d-dropdown-trigger>
          <d-button variant="ghost" size="sm" aria-label="More">
            <template #leading><d-icon-more-horizontal /></template>
          </d-button>
        </d-dropdown-trigger>
        <d-dropdown-content align="end">
          <d-dropdown-item to="/button">Go to Button</d-dropdown-item>
          <d-dropdown-item to="/input">Go to Input</d-dropdown-item>
        </d-dropdown-content>
      </d-dropdown>
    </k-section>
  </k-page>
</template>
