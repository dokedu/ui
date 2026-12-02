<script setup lang="ts">
const defaultPinned = ref(false)
const starred = ref({ md: true, sm: true })
const pinned = ref({ md: false, sm: false })
const iconStarred = ref({ md: true, sm: true })
const sizes = ["md", "sm"] as const
</script>

<template>
  <k-page title="Toggle" description="A button that stays pressed until it's clicked again.">
    <k-section>
      <d-toggle v-model="defaultPinned">Pinned</d-toggle>
    </k-section>

    <k-section v-for="size in sizes" :key="size" :title="kitchenLabel(size)">
      <d-toggle v-model="starred[size]" :size="size">
        <template #leading><d-icon-star :class="starred[size] && '[&_*]:fill-current'" /></template>
        Starred
      </d-toggle>
      <d-toggle v-model="pinned[size]" :size="size">Pinned</d-toggle>
      <d-toggle v-model="iconStarred[size]" :size="size" aria-label="Star">
        <template #leading><d-icon-star :class="iconStarred[size] && '[&_*]:fill-current'" /></template>
      </d-toggle>
    </k-section>

    <k-section title="States">
      <d-toggle disabled>Disabled</d-toggle>
      <d-toggle :model-value="true" disabled>Pressed and disabled</d-toggle>
    </k-section>
  </k-page>
</template>
