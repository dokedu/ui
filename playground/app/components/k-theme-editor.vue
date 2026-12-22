<script setup lang="ts">
const { appearance } = defineProps<{ appearance: ReturnType<typeof useKitchenTheme> }>()
const { prefs, custom, editing, choose, add, remove, canAdd, options, customOptions, systemOptions } = appearance
// Reka caches the selected text. Refresh on rename, keeping focus when selection changes.
const names = computed(() => JSON.stringify(prefs.value.custom.map((t) => t.name)))
const confirming = ref(false)
watch([editing, custom], () => {
  confirming.value = false
})
const slots = ["light", "dark"] as const
const fields = [
  ["background", "Background"],
  ["accent", "Accent"],
] as const
const contrast = computed({
  get: () => [custom.value?.contrast ?? 50],
  set: (v: number[]) => {
    if (custom.value) custom.value.contrast = v[0] ?? 50
  },
})
function pick(field: "background" | "accent", event: Event) {
  const value = (event.target as HTMLInputElement).value.trim().replace(/^([a-f0-9]{6})$/i, "#$1")
  if (custom.value && /^#[a-f0-9]{6}$/i.test(value)) custom.value[field] = value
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
    <d-popover-content align="end" class="w-80 space-y-4 p-4!">
      <d-field label="Interface theme">
        <k-theme-select :model-value="prefs.choice" :options="options" @update:model-value="choose" />
      </d-field>
      <template v-if="prefs.choice === 'auto'">
        <d-field v-for="slot in slots" :key="slot" :label="slot === 'light' ? 'Light appearance' : 'Dark appearance'">
          <k-theme-select v-model="prefs.system[slot]" :options="systemOptions(slot)" />
        </d-field>
      </template>
      <template v-if="prefs.choice === 'custom' && custom">
        <div class="flex items-end gap-2">
          <d-field label="Custom themes">
            <k-theme-select
              :key="names"
              :model-value="`saved:${prefs.selected}`"
              :options="customOptions"
              @update:model-value="prefs.selected = Number($event.split(':')[1])"
            />
          </d-field>
          <d-button @click="editing = !editing">{{ editing ? "Done" : "Edit" }}</d-button>
          <d-button v-if="canAdd" aria-label="New custom theme" @click="add">
            <template #leading><d-icon-plus /></template>
          </d-button>
        </div>
        <div v-if="editing" class="space-y-3">
          <d-field label="Theme name">
            <d-input v-model="custom.name" maxlength="24" placeholder="Custom theme" />
          </d-field>
          <div v-for="[key, label] in fields" :key="key" class="flex items-center justify-between">
            <span>{{ label }}</span>
            <div
              class="flex items-center gap-2 rounded-lg px-2 py-1 material-default focus-within:ring-2 focus-within:ring-focus"
            >
              <label
                class="relative size-5 overflow-hidden rounded-md ring-1 ring-neutral-subtle ring-inset"
                :style="{ backgroundColor: custom[key] }"
                ><input
                  type="color"
                  :aria-label="label"
                  :value="custom[key]"
                  class="absolute inset-0 size-full opacity-0"
                  @input="pick(key, $event)"
              /></label>
              <input
                class="w-17 font-mono text-xs uppercase outline-none"
                :aria-label="label + ' hex'"
                maxlength="7"
                spellcheck="false"
                :value="custom[key]"
                @change="
                  pick(key, $event)
                  ;($event.target as HTMLInputElement).value = custom[key]
                "
              />
            </div>
          </div>
          <d-field label="Contrast"
            ><div class="flex items-center gap-3">
              <d-slider v-model="contrast" /><span class="w-7 text-right text-neutral-subtle tabular-nums">{{
                custom.contrast
              }}</span>
            </div></d-field
          >
          <div v-if="prefs.custom.length > 1" class="flex items-center justify-between">
            <d-button variant="ghost" tone="danger" @click="confirming ? remove() : (confirming = true)">{{
              confirming ? "Confirm deletion" : "Delete theme"
            }}</d-button>
            <d-button v-if="confirming" variant="ghost" @click="confirming = false">Cancel</d-button>
          </div>
        </div>
      </template>
    </d-popover-content>
  </d-popover>
</template>
