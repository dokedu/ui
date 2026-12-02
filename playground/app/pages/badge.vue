<script setup lang="ts">
const variants = ["soft", "solid", "outline"] as const
const tones = ["neutral", "danger", "success", "warning", "info", "purple"] as const
</script>

<template>
  <k-page title="Badge" description="A short status or count label.">
    <k-section>
      <d-badge>Team</d-badge>
    </k-section>

    <k-section v-for="variant in variants" :key="variant" :title="kitchenLabel(variant)">
      <d-badge v-for="tone in tones" :key="tone" :variant="variant" :tone="tone">{{ tone }}</d-badge>
    </k-section>

    <k-section title="With an icon">
      <d-badge tone="success"><d-icon-check />Active</d-badge>
      <d-badge tone="warning" variant="outline"><d-icon-warning />Expiring</d-badge>
      <d-badge><d-icon-users />Team</d-badge>
    </k-section>
  </k-page>
</template>
