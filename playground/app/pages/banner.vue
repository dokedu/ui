<script setup lang="ts">
import { DIconCheck, DIconInfo, DIconClose, DIconWarning } from "#components"

const tones = [
  { tone: "neutral", icon: DIconInfo },
  { tone: "danger", icon: DIconClose },
  { tone: "success", icon: DIconCheck },
  { tone: "warning", icon: DIconWarning },
  { tone: "info", icon: DIconInfo },
  { tone: "purple", icon: DIconInfo },
] as const
const open = ref(true)
const oneLineOpen = ref(true)
</script>

<template>
  <k-page title="Banner" description="An inline message about the page or section it sits in.">
    <k-section>
      <d-banner title="Workspace updated" description="The workspace settings were updated for every member.">
        <template #leading><d-icon-info /></template>
      </d-banner>
    </k-section>

    <k-section title="Tones">
      <d-banner
        v-for="{ tone, icon } in tones"
        :key="tone"
        :tone="tone"
        :title="kitchenLabel(tone)"
        description="The workspace settings were updated for every member."
      >
        <template #leading><component :is="icon" /></template>
      </d-banner>
    </k-section>

    <k-section title="Title or description only">
      <d-banner tone="info" title="Invitations expire after seven days." />
      <d-banner tone="warning" description="Your trial ends in three days. Choose a plan to keep your workspace." />
    </k-section>

    <k-section title="Actions and dismiss">
      <d-banner
        v-model:open="open"
        tone="danger"
        title="Payment failed"
        description="We couldn't charge the card on file for this organization."
        dismissible
      >
        <template #leading><d-icon-close /></template>
        <template #actions><d-button size="sm">Update card</d-button></template>
      </d-banner>
      <d-banner v-model:open="oneLineOpen" tone="warning" title="Your trial ends in three days." dismissible>
        <template #leading><d-icon-warning /></template>
        <template #actions><d-button size="sm">Choose a plan</d-button></template>
      </d-banner>
      <d-button v-if="!open || !oneLineOpen" @click="((open = true), (oneLineOpen = true))">Show again</d-button>
    </k-section>

    <k-section title="With and without an icon">
      <d-banner title="Three people joined your team this week.">
        <template #leading><d-icon-users /></template>
      </d-banner>
      <d-banner tone="purple" title="Without an icon" description="Leave #leading out." />
    </k-section>
  </k-page>
</template>
