<script setup lang="ts">
const defaultVolume = ref([40])
const volume = ref([40])
const smallVolume = ref([40])
const seats = ref([40])
const budget = ref([20, 80])
const range = ref([20, 80])
</script>

<template>
  <k-page title="Slider" description="Picks a number, or a range, by dragging along a track.">
    <k-section>
      <div class="w-72">
        <d-slider v-model="defaultVolume" aria-label="Volume" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-72 flex-col gap-4">
        <d-slider v-model="volume" />
        <d-slider v-model="smallVolume" size="sm" />
      </div>
    </k-section>

    <k-section title="Range">
      <div class="w-72">
        <d-slider v-model="range" :step="5" />
      </div>
    </k-section>

    <k-section title="Disabled">
      <div class="w-72">
        <d-slider :model-value="[60]" disabled />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-72 flex-col gap-4">
        <d-field label="Seats" description="How many people the team can add">
          <d-slider v-model="seats" :max="50" />
        </d-field>
        <d-field label="Budget" error="Pick a narrower range">
          <d-slider v-model="budget" />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
