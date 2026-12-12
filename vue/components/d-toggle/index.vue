<script setup lang="ts">
// A button that stays pressed (bold, pin, mute), on reka-ui's Toggle around a ghost d-button. Icon-only toggles are
// square; give them an aria-label

import { Toggle } from "reka-ui"

import DButton from "#/components/d-button/index.vue"

const { size = "md", disabled = false } = defineProps<{ size?: "md" | "sm"; disabled?: boolean }>()
const pressed = defineModel<boolean>({ default: false })
const slots = defineSlots<{ default?: () => unknown; leading?: () => unknown }>()
</script>

<template>
  <Toggle v-model="pressed" :disabled="disabled" as-child>
    <d-button variant="ghost" :size="size" :disabled="disabled">
      <template v-if="slots.leading" #leading><slot name="leading" /></template>
      <template v-if="slots.default" #default><slot /></template>
    </d-button>
  </Toggle>
</template>
