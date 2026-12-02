<script setup lang="ts">
const defaultTab = ref("members")
const tabs = ref({ line: "members", pill: "members", plain: "members" })
const sizeTabs = ref({
  md: { line: "members", pill: "members", plain: "members" },
  sm: { line: "members", pill: "members", plain: "members" },
})
const stillTabs = ref({ line: "members", pill: "members", plain: "members" })
const variants = ["line", "pill", "plain"] as const
const sizes = ["md", "sm"] as const
</script>

<template>
  <k-page title="Tabs" description="Switches between panels in place.">
    <k-section>
      <d-tabs v-model="defaultTab" class="w-full">
        <d-tabs-list>
          <d-tabs-trigger value="members">Members</d-tabs-trigger>
          <d-tabs-trigger value="invites">Invites</d-tabs-trigger>
          <d-tabs-trigger value="settings">Settings</d-tabs-trigger>
        </d-tabs-list>
        <d-tabs-content value="members" class="text-neutral-subtle">Everyone in the workspace.</d-tabs-content>
        <d-tabs-content value="invites" class="text-neutral-subtle">Invitations waiting for an answer.</d-tabs-content>
        <d-tabs-content value="settings" class="text-neutral-subtle">Name, icon and defaults.</d-tabs-content>
      </d-tabs>
    </k-section>

    <k-section v-for="variant in variants" :key="variant" :title="kitchenLabel(variant)">
      <d-tabs v-model="tabs[variant]" class="w-full">
        <d-tabs-list :variant="variant">
          <d-tabs-trigger value="members">
            <template #leading><d-icon-users /></template>
            Members
          </d-tabs-trigger>
          <d-tabs-trigger value="invites">
            Invites
            <template #trailing>3</template>
          </d-tabs-trigger>
          <d-tabs-trigger value="settings">Settings</d-tabs-trigger>
          <d-tabs-trigger value="billing" disabled>Billing</d-tabs-trigger>
        </d-tabs-list>
        <d-tabs-content value="members" class="text-neutral-subtle">Everyone in the workspace.</d-tabs-content>
        <d-tabs-content value="invites" class="text-neutral-subtle">Invitations waiting for an answer.</d-tabs-content>
        <d-tabs-content value="settings" class="text-neutral-subtle">Name, icon and defaults.</d-tabs-content>
      </d-tabs>
    </k-section>

    <k-section title="Without animation">
      <div class="flex w-full flex-col gap-4">
        <d-tabs v-for="variant in variants" :key="variant" v-model="stillTabs[variant]">
          <d-tabs-list :variant="variant" static>
            <d-tabs-trigger value="members">
              <template #leading><d-icon-users /></template>
              Members
            </d-tabs-trigger>
            <d-tabs-trigger value="invites">Invites</d-tabs-trigger>
            <d-tabs-trigger value="settings">Workspace settings</d-tabs-trigger>
          </d-tabs-list>
        </d-tabs>
      </div>
    </k-section>

    <k-section title="Sizes">
      <div v-for="size in sizes" :key="size" class="flex w-full flex-col gap-3">
        <d-tabs v-for="variant in variants" :key="variant" v-model="sizeTabs[size][variant]">
          <d-tabs-list :variant="variant" :size="size">
            <d-tabs-trigger value="members">Members</d-tabs-trigger>
            <d-tabs-trigger value="invites">Invites</d-tabs-trigger>
            <d-tabs-trigger value="settings">Settings</d-tabs-trigger>
          </d-tabs-list>
        </d-tabs>
      </div>
    </k-section>
  </k-page>
</template>
