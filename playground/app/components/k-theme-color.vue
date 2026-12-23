<script setup lang="ts">
// Let d-input own the field and focus states. Only complete hex values update the live theme.
import { themeTokens } from "#/utils/theme-colors"

const { label } = defineProps<{ label: string }>()
const color = defineModel<string>({ required: true })
const picker = useTemplateRef("picker")
const draft = ref(color.value)
watch(color, (value) => {
  draft.value = value
})
const ink = computed(
  () => themeTokens({ background: color.value, accent: color.value, contrast: 50 })["--text-color-on-accent"],
)
function update(value: string) {
  draft.value = value
  if (/^#?[a-f0-9]{6}$/i.test(value)) color.value = value.startsWith("#") ? value : `#${value}`
}
</script>

<template>
  <div class="w-full [&>label]:bg-(--swatch) [&>label>span]:text-(--ink)" :style="{ '--swatch': color, '--ink': ink }">
    <d-input
      :model-value="draft"
      :aria-label="label + ' hex'"
      maxlength="7"
      spellcheck="false"
      class="uppercase text-(--ink)!"
      @update:model-value="update"
      @blur="draft = color"
    >
      <template #leading>
        <button
          type="button"
          :aria-label="'Pick ' + label.toLowerCase() + ' color'"
          class="flex h-8 items-center"
          @click.prevent="picker?.click()"
        >
          <d-icon-pipette class="size-4" />
        </button>
      </template>
      <template #trailing>
        <button
          type="button"
          tabindex="-1"
          :aria-label="'Open ' + label.toLowerCase() + ' picker'"
          class="flex h-8 items-center"
          @click.prevent="picker?.click()"
        >
          <d-chevron-up-down class="size-4" />
        </button>
      </template>
    </d-input>
    <input ref="picker" hidden type="color" :value="color" @input="update(($event.target as HTMLInputElement).value)" />
  </div>
</template>
