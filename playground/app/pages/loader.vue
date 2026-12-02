<script setup lang="ts">
const sizes = ["lg", "md", "sm"] as const
</script>

<template>
  <k-page title="Loader" description="A loading indicator in the current text color.">
    <k-section>
      <d-loader />
    </k-section>

    <k-section title="Variants">
      <d-loader variant="spinner" />
      <d-loader variant="grid" />
    </k-section>

    <k-section title="Sizes">
      <d-loader v-for="size in sizes" :key="size" :size="size" />
      <d-loader v-for="size in sizes" :key="`grid-${size}`" variant="grid" :size="size" />
    </k-section>

    <k-section title="Colors">
      <d-loader class="text-neutral-weak" />
      <d-loader class="text-accent" />
      <d-loader class="text-danger" />
      <d-loader variant="grid" class="text-neutral-weak" />
      <d-loader variant="grid" class="text-accent" />
      <d-loader variant="grid" class="text-danger" />
    </k-section>

    <k-section title="In context">
      <d-button disabled>
        <template #leading><d-loader size="sm" label="Saving" /></template>
        Saving
      </d-button>
      <span class="flex items-center gap-2 text-neutral-subtle"><d-loader /> Loading members</span>
      <span class="flex items-center gap-2 text-neutral-subtle">
        <d-loader variant="grid" size="sm" label="Running" /> Installing dependencies
      </span>
    </k-section>
  </k-page>
</template>
