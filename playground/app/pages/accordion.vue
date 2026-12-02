<script setup lang="ts">
const defaultOpen = ref<string | string[]>("general")
const open = ref<string | string[]>("general")
const multiple = ref<string | string[]>(["general"])
</script>

<template>
  <k-page title="Accordion" description="Stacked sections that open in place.">
    <k-section>
      <d-accordion v-model="defaultOpen" class="w-full max-w-md">
        <d-accordion-item value="general">
          <d-accordion-trigger>General</d-accordion-trigger>
          <d-accordion-content>The workspace name, icon and default language.</d-accordion-content>
        </d-accordion-item>
        <d-accordion-item value="members">
          <d-accordion-trigger>Members</d-accordion-trigger>
          <d-accordion-content>Who can join and which role new members get.</d-accordion-content>
        </d-accordion-item>
        <d-accordion-item value="notifications">
          <d-accordion-trigger>Notifications</d-accordion-trigger>
          <d-accordion-content>Which updates the team gets by email.</d-accordion-content>
        </d-accordion-item>
      </d-accordion>
    </k-section>

    <k-section title="Single">
      <d-accordion v-model="open" class="w-full max-w-md">
        <d-accordion-item value="general">
          <d-accordion-trigger>General</d-accordion-trigger>
          <d-accordion-content>The workspace name, icon and default language.</d-accordion-content>
        </d-accordion-item>
        <d-accordion-item value="members">
          <d-accordion-trigger>
            <template #leading><d-icon-users /></template>
            Members
            <template #trailing>12</template>
          </d-accordion-trigger>
          <d-accordion-content>Who can join and which role new members get.</d-accordion-content>
        </d-accordion-item>
        <d-accordion-item value="danger" disabled>
          <d-accordion-trigger>Danger zone</d-accordion-trigger>
          <d-accordion-content>Delete the workspace.</d-accordion-content>
        </d-accordion-item>
      </d-accordion>
    </k-section>

    <k-section title="Multiple">
      <d-accordion v-model="multiple" type="multiple" class="w-full max-w-md">
        <d-accordion-item v-for="section in ['general', 'members', 'notifications']" :key="section" :value="section">
          <d-accordion-trigger class="capitalize">{{ section }}</d-accordion-trigger>
          <d-accordion-content>Settings for {{ section }} in this workspace.</d-accordion-content>
        </d-accordion-item>
      </d-accordion>
    </k-section>
  </k-page>
</template>
