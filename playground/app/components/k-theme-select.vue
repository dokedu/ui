<script setup lang="ts">
import type { ThemeColors } from "#/utils/theme-colors"

const { options } = defineProps<{ options: { label: string; value: string; colors?: ThemeColors }[] }>()
const model = defineModel<string>({ required: true })
const selected = computed(() => options.find((o) => o.value === model.value))
</script>
<template>
  <!-- Match the vertical inset of the 21px sample in the 32px trigger. -->
  <d-select v-model="model" class="pl-[5.5px]">
    <template #leading><k-theme-sample :colors="selected?.colors" /></template>
    <d-select-item v-for="option in options" :key="option.value" :value="option.value">
      <span class="flex items-center gap-2"><k-theme-sample :colors="option.colors" />{{ option.label }}</span>
    </d-select-item>
  </d-select>
</template>
