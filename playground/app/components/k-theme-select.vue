<script setup lang="ts">
import type { ThemeColors } from "#/utils/theme-colors"

const { options } = defineProps<{ options: { label: string; value: string; colors?: ThemeColors }[] }>()
const model = defineModel<string>({ required: true })
const selected = computed(() => options.find((o) => o.value === model.value))
</script>
<template>
  <d-select v-model="model">
    <template #leading>
      <k-theme-sample :colors="selected?.colors" />
    </template>
    <d-select-item v-for="option in options" :key="option.value" :value="option.value">
      <template #leading><k-theme-sample :colors="option.colors" /></template>
      {{ option.label }}
    </d-select-item>
  </d-select>
</template>
