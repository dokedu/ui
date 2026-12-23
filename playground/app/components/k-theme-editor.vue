<script setup lang="ts">
// Theme choices and their live editor share the toolbar’s preferences.
const { prefs, custom, editing, choose, add, remove, canAdd, options, customOptions, systemOptions } =
  inject(kitchenThemeKey)!
// Reka caches the selected text. Refresh on rename, keeping focus when selection changes.
const names = computed(() => JSON.stringify(prefs.value.custom.map((t) => t.name)))
const confirming = ref(false)
watch([editing, custom], () => {
  confirming.value = false
})
const slots = ["light", "dark"] as const
const fields = [
  ["accent", "Accent"],
  ["background", "Background"],
] as const
const contrast = computed({
  get: () => [custom.value?.contrast ?? 50],
  set: (v: number[]) => {
    if (custom.value) custom.value.contrast = v[0] ?? 50
  },
})
</script>

<template>
  <d-settings-group>
    <d-settings-row
      title="Interface theme"
      description="Choose a color scheme or create your own."
      control-layout="responsive"
    >
      <template #control>
        <div class="w-52">
          <k-theme-select :model-value="prefs.choice" :options="options" @update:model-value="choose" />
        </div>
      </template>
    </d-settings-row>
    <template v-if="prefs.choice === 'auto'">
      <d-settings-row
        v-for="slot in slots"
        :key="slot"
        :title="slot === 'light' ? 'Light appearance' : 'Dark appearance'"
        control-layout="responsive"
      >
        <template #control>
          <div class="w-52"><k-theme-select v-model="prefs.system[slot]" :options="systemOptions(slot)" /></div>
        </template>
      </d-settings-row>
    </template>
    <template v-if="prefs.choice === 'custom' && custom">
      <d-settings-row
        title="Custom themes"
        :description="editing ? 'Changes are saved automatically.' : undefined"
        control-layout="responsive"
      >
        <template #control>
          <div class="flex w-full min-w-0 items-center gap-2">
            <k-theme-select
              :key="names"
              :model-value="`saved:${prefs.selected}`"
              :options="customOptions"
              @update:model-value="prefs.selected = Number($event.split(':')[1])"
            />
            <d-button @click="editing = !editing">{{ editing ? "Done" : "Edit" }}</d-button>
            <d-button v-if="canAdd" aria-label="New custom theme" @click="add"
              ><template #leading><d-icon-plus /></template
            ></d-button>
          </div>
        </template>
      </d-settings-row>
      <template v-if="editing">
        <d-settings-row title="Theme name" control-layout="responsive">
          <template #control>
            <div class="flex w-full items-center gap-2">
              <k-theme-sample :colors="custom" />
              <d-input v-model="custom.name" maxlength="24" placeholder="Custom theme" />
            </div>
          </template>
        </d-settings-row>
        <d-settings-row v-for="[key, label] in fields" :key="key" :title="label" control-layout="responsive">
          <template #control><k-theme-color v-model="custom[key]" :label="label" /></template>
        </d-settings-row>
        <d-settings-row title="Contrast" control-layout="responsive">
          <template #control>
            <div class="flex w-full items-center gap-3">
              <d-slider v-model="contrast" /><span class="w-7 text-right text-neutral-subtle tabular-nums">{{
                custom.contrast
              }}</span>
            </div>
          </template>
        </d-settings-row>
        <div v-if="prefs.custom.length > 1" class="flex items-center justify-end gap-2 px-4 py-3">
          <d-button v-if="confirming" variant="ghost" @click="confirming = false">Cancel</d-button>
          <d-button variant="ghost" tone="danger" @click="confirming ? remove() : (confirming = true)">{{
            confirming ? "Confirm deletion" : "Delete theme"
          }}</d-button>
        </div>
      </template>
    </template>
  </d-settings-group>
</template>
