<script setup lang="ts">
const tones = ["neutral", "danger", "success", "warning", "info", "purple"] as const
const variants = ["solid", "soft", "outline"] as const
</script>

<template>
  <k-page title="Tone icon" description="An icon on a small square in a tone.">
    <k-section>
      <d-tone-icon tone="success"><d-icon-check /></d-tone-icon>
      <d-tone-icon tone="danger"><d-icon-close /></d-tone-icon>
      <d-tone-icon tone="warning"><d-icon-warning /></d-tone-icon>
      <d-tone-icon tone="info"><d-icon-info /></d-tone-icon>
    </k-section>

    <k-section v-for="variant in variants" :key="variant" :title="kitchenLabel(variant)">
      <d-tone-icon v-for="tone in tones" :key="tone" :tone="tone" :variant="variant">
        <d-icon-users />
      </d-tone-icon>
    </k-section>

    <k-section title="Sizes">
      <d-tone-icon variant="soft" tone="info"><d-icon-inbox /></d-tone-icon>
      <d-tone-icon variant="soft" tone="info" size="lg"><d-icon-inbox /></d-tone-icon>
      <d-tone-icon variant="outline" size="lg"><d-icon-inbox /></d-tone-icon>
    </k-section>
  </k-page>
</template>
