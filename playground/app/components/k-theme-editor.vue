<script setup lang="ts">
import { defaultTheme, themePresets } from "#/utils/theme-colors"
import type { ThemeColors } from "#/utils/theme-colors"

const { mode } = defineProps<{ mode: "light" | "dark" }>()
const model = defineModel<ThemeColors & { name: string }>({ required: true })
const fields = [
  ["background", "Background"],
  ["accent", "Accent"],
] as const
const contrast = computed({
  get: () => [model.value.contrast],
  set: (v: number[]) => {
    model.value = { ...model.value, contrast: v[0] ?? 50 }
  },
})
function pick(field: "background" | "accent", event: Event) {
  const value = (event.target as HTMLInputElement).value.trim().replace(/^([a-f0-9]{6})$/i, "#$1")
  if (/^#[a-f0-9]{6}$/i.test(value)) model.value = { ...model.value, [field]: value, name: "Custom" }
}
</script>
<template>
  <d-popover>
    <d-popover-trigger>
      <d-button aria-label="Edit theme">
        <template #leading
          ><span class="size-4 rounded-full bg-accent ring-1 ring-neutral-subtle ring-inset"
        /></template>
        <span class="hidden sm:block">Theme</span>
      </d-button>
    </d-popover-trigger>
    <d-popover-content align="end" class="w-80 p-4!">
      <div class="flex items-center justify-between">
        <h2 class="font-medium">{{ mode === "light" ? "Light theme" : "Dark theme" }}</h2>
        <d-button size="sm" variant="ghost" @click="model = { ...defaultTheme[mode] }">Reset</d-button>
      </div>
      <div class="mt-3 mb-4 flex justify-between">
        <button
          v-for="preset in themePresets[mode]"
          :key="preset.name"
          :aria-label="preset.name"
          :title="preset.name"
          :aria-pressed="model.name === preset.name"
          class="size-9 rounded-lg p-1 ring-neutral-strong focus-visible:ring-2 focus-visible:ring-focus aria-pressed:ring-1"
          @click="model = { ...preset, contrast: model.contrast }"
        >
          <span
            class="flex size-full items-center justify-center rounded-md ring-1 ring-neutral-subtle ring-inset"
            :style="{ backgroundColor: preset.background }"
            ><span class="size-4 rounded-full" :style="{ backgroundColor: preset.accent }"
          /></span>
        </button>
      </div>
      <div class="space-y-3">
        <div v-for="[key, label] in fields" :key="key" class="flex items-center justify-between">
          <span>{{ label }}</span>
          <div
            class="flex items-center gap-2 rounded-lg px-2 py-1 material-default focus-within:ring-2 focus-within:ring-focus"
          >
            <label
              class="relative size-5 overflow-hidden rounded-md ring-1 ring-neutral-subtle ring-inset"
              :style="{ backgroundColor: model[key] }"
              ><input
                type="color"
                :aria-label="label"
                :value="model[key]"
                class="absolute inset-0 size-full opacity-0"
                @input="pick(key, $event)"
            /></label>
            <input
              class="w-17 font-mono text-xs uppercase outline-none"
              :aria-label="label + ' hex'"
              maxlength="7"
              spellcheck="false"
              :value="model[key]"
              @change="
                pick(key, $event)
                ;($event.target as HTMLInputElement).value = model[key]
              "
            />
          </div>
        </div>
        <d-field label="Contrast"
          ><div class="flex items-center gap-3">
            <d-slider v-model="contrast" /><span class="w-7 text-right text-neutral-subtle tabular-nums">{{
              model.contrast
            }}</span>
          </div></d-field
        >
      </div>
    </d-popover-content>
  </d-popover>
</template>
