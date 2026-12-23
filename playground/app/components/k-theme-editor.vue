<script setup lang="ts">
// Theme choices and their live editor share the toolbar’s preferences.
const { prefs, custom, editing, choose, add, remove, canAdd, options, customOptions, systemOptions } =
  inject(kitchenThemeKey)!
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
    <d-settings-row title="Interface theme" description="Choose or customize a theme." control-layout="responsive">
      <template #control>
        <div class="max-w-full">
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
      <d-settings-row v-if="!editing" title="Custom themes" control-layout="responsive">
        <template #control>
          <div class="flex w-full min-w-0 items-center gap-2">
            <k-theme-select
              :model-value="`saved:${prefs.selected}`"
              :options="customOptions"
              @update:model-value="prefs.selected = Number($event.split(':')[1])"
            />
            <d-button @click="editing = true">Edit</d-button>
            <d-button v-if="canAdd" aria-label="New custom theme" @click="add"
              ><template #leading><d-icon-plus /></template
            ></d-button>
          </div>
        </template>
      </d-settings-row>
      <template v-else>
        <d-settings-row
          :title="`Edit “${customOptions[prefs.selected]?.label}”`"
          description="Changes are saved automatically."
        />
        <div role="group" aria-label="Theme colors" class="space-y-2 py-1 [&_label]:text-neutral-subtle">
          <d-settings-row title="Theme name" control-layout="responsive">
            <template #control>
              <div class="flex w-full items-center gap-2">
                <k-theme-sample class="h-8!" :colors="custom" />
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
        </div>
        <div class="flex items-center gap-2 p-4">
          <d-button v-if="confirming" variant="ghost" @click="confirming = false">Cancel</d-button>
          <d-button
            v-if="prefs.custom.length > 1"
            variant="ghost"
            tone="danger"
            @click="confirming ? remove() : (confirming = true)"
            >{{ confirming ? "Confirm deletion" : "Delete theme" }}</d-button
          >
          <d-button v-if="!confirming" class="ml-auto" variant="solid" @click="editing = false">Done</d-button>
        </div>
      </template>
    </template>
  </d-settings-group>
</template>
