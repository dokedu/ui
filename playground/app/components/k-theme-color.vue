<script setup lang="ts">
// Keep the hex value editable over the native color picker.
import { fieldKey } from "#/utils/field"
import { themeTokens } from "#/utils/theme-colors"

const { label } = defineProps<{ label: string }>()
const color = defineModel<string>({ required: true })
const field = inject(fieldKey)
const ink = computed(
  () => themeTokens({ background: color.value, accent: color.value, contrast: 50 })["--text-color-on-accent"],
)
function pick(event: Event) {
  const input = event.target as HTMLInputElement
  const value = input.value.trim().replace(/^([a-f0-9]{6})$/i, "#$1")
  if (/^#[a-f0-9]{6}$/i.test(value)) color.value = value
  if (event.type === "change") input.value = color.value
}
</script>

<template>
  <div
    class="relative flex h-8 w-full items-center gap-2 rounded-lg px-2.5 ring-1 ring-neutral-subtle ring-inset focus-within:ring-2 focus-within:ring-focus"
    :style="{ backgroundColor: color, color: ink }"
  >
    <d-icon-pipette class="size-4" />
    <input
      type="color"
      :id="field?.id"
      :aria-label="label"
      :value="color"
      class="absolute inset-0 size-full opacity-0"
      @input="pick"
    />
    <input
      class="relative w-18 font-mono text-xs uppercase outline-none"
      :aria-label="label + ' hex'"
      maxlength="7"
      spellcheck="false"
      :value="color"
      @input="pick"
      @change="pick"
    />
    <d-chevron-up-down class="ml-auto size-4 pointer-events-none" />
  </div>
</template>
