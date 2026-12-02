<script setup lang="ts">
const defaultOn = ref(true)
const off = ref(false)
const showArchived = ref(true)
const publicProfile = ref(true)
const singleSignOn = ref(false)
</script>

<template>
  <k-page title="Switch" description="An on/off toggle for settings that apply right away.">
    <k-section>
      <d-switch v-model="defaultOn" label="Show archived teams" />
    </k-section>

    <k-section title="States">
      <d-switch :model-value="false" aria-label="Off" />
      <d-switch :model-value="true" aria-label="On" />
      <d-switch :model-value="false" disabled aria-label="Disabled" />
      <d-switch :model-value="true" disabled aria-label="Disabled and on" />
    </k-section>

    <k-section title="With a label">
      <div class="flex flex-col gap-2">
        <d-switch v-model="showArchived" label="Show archived workspaces" />
        <d-switch v-model="off" label="Hide inactive members" />
        <d-switch label="Disabled" disabled />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-72 flex-col gap-4">
        <d-field label="Public profile" description="Anyone in the organization can see it">
          <d-switch v-model="publicProfile" />
        </d-field>
        <d-field label="Single sign-on" error="Connect an identity provider first">
          <d-switch v-model="singleSignOn" />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
