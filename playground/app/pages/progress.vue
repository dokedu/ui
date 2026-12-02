<script setup lang="ts">
const tones = ["neutral", "danger", "success", "warning", "info", "purple"] as const
const sizes = ["lg", "md", "sm"] as const

const value = ref(10)
useIntervalFn(() => (value.value = value.value >= 100 ? 0 : value.value + 10), 800)
</script>

<template>
  <k-page title="Progress" description="How far a task has come.">
    <k-section>
      <d-progress :value="60" aria-label="Uploading files" />
    </k-section>

    <k-section title="Live">
      <d-progress :value="value" aria-label="Uploading files" />
    </k-section>

    <k-section title="Tones">
      <div class="flex w-full flex-col gap-3">
        <d-progress v-for="tone in tones" :key="tone" :tone="tone" :value="60" :aria-label="`Tone ${tone}`" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-full flex-col gap-3">
        <d-progress v-for="size in sizes" :key="size" :size="size" :value="40" :aria-label="`Size ${size}`" />
      </div>
    </k-section>

    <k-section title="Indeterminate">
      <d-progress :value="null" aria-label="Preparing export" />
    </k-section>
  </k-page>
</template>
