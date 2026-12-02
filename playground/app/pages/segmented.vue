<script setup lang="ts">
const defaultPeriod = ref("week")
const view = ref("list")
const iconView = ref("list")
const period = ref({ md: "week", sm: "week" })
const sizes = ["md", "sm"] as const
const still = ref({ md: "week", sm: "week" })
</script>

<template>
  <k-page title="Segmented" description="Picks exactly one of a few options.">
    <k-section>
      <d-segmented v-model="defaultPeriod" aria-label="Period">
        <d-segmented-item value="day">Day</d-segmented-item>
        <d-segmented-item value="week">Week</d-segmented-item>
        <d-segmented-item value="month">Month</d-segmented-item>
      </d-segmented>
    </k-section>

    <k-section v-for="size in sizes" :key="size" :title="kitchenLabel(size)">
      <d-segmented v-model="period[size]" :size="size" aria-label="Period">
        <d-segmented-item value="day">Day</d-segmented-item>
        <d-segmented-item value="week">Week</d-segmented-item>
        <d-segmented-item value="month">Month</d-segmented-item>
        <d-segmented-item value="year" disabled>Year</d-segmented-item>
      </d-segmented>
    </k-section>

    <k-section title="Without animation">
      <div class="flex flex-col items-center gap-3">
        <d-segmented v-for="size in sizes" :key="size" v-model="still[size]" :size="size" static aria-label="Period">
          <d-segmented-item value="day">Day</d-segmented-item>
          <d-segmented-item value="week">Week</d-segmented-item>
          <d-segmented-item value="month">Month</d-segmented-item>
          <d-segmented-item value="quarter">Quarter</d-segmented-item>
        </d-segmented>
      </div>
    </k-section>

    <k-section title="Icons">
      <d-segmented v-model="view" aria-label="View">
        <d-segmented-item value="list">
          <template #leading><d-icon-inbox /></template>
          List
        </d-segmented-item>
        <d-segmented-item value="people">
          <template #leading><d-icon-users /></template>
          People
        </d-segmented-item>
      </d-segmented>
      <d-segmented v-model="iconView" size="sm" aria-label="View">
        <d-segmented-item value="list" aria-label="List">
          <template #leading><d-icon-inbox /></template>
        </d-segmented-item>
        <d-segmented-item value="people" aria-label="People">
          <template #leading><d-icon-users /></template>
        </d-segmented-item>
      </d-segmented>
    </k-section>

    <k-section title="Disabled">
      <d-segmented model-value="week" disabled aria-label="Period">
        <d-segmented-item value="day">Day</d-segmented-item>
        <d-segmented-item value="week">Week</d-segmented-item>
      </d-segmented>
    </k-section>
  </k-page>
</template>
