<script setup lang="ts">
// A d-input for passwords, API keys and tokens: hidden by default, with a button to show it. Password managers are
// told to leave it alone, since it holds a key for a service, not the user's login.

import { useToggle } from "@vueuse/core"

import DButton from "#/components/d-button/index.vue"
import DInput from "#/components/d-input/index.vue"
import DIconEye from "#icons/eye"
import DIconEyeOff from "#icons/eye-off"

defineOptions({ inheritAttrs: false })

const {
  size = "md",
  placeholder,
  disabled = false,
  revealLabel = "Show",
  hideLabel = "Hide",
} = defineProps<{
  size?: "md" | "sm"
  placeholder?: string
  disabled?: boolean
  revealLabel?: string
  hideLabel?: string
}>()
const model = defineModel<string>({ default: "" })

const [revealed, toggle] = useToggle(false)
</script>

<template>
  <d-input
    v-model="model"
    :size="size"
    :placeholder="placeholder"
    :disabled="disabled"
    :type="revealed ? 'text' : 'password'"
    autocomplete="off"
    spellcheck="false"
    v-bind="{ 'data-1p-ignore': true, 'data-bwignore': true, 'data-lpignore': 'true', ...$attrs }"
  >
    <template #trailing>
      <d-button
        variant="ghost"
        size="inline"
        class="-mr-1.5"
        :aria-label="revealed ? hideLabel : revealLabel"
        :aria-pressed="revealed"
        :disabled="disabled"
        @click="toggle()"
      >
        <template #leading><d-icon-eye-off v-if="revealed" /><d-icon-eye v-else /></template>
      </d-button>
    </template>
  </d-input>
</template>
