<script setup lang="ts">
const members = Array.from({ length: 30 }, (_, index) => `Member ${index + 1}`)
const types = ["hover", "always"] as const
</script>

<template>
  <k-page title="Scroll area" description="Thin overlay scrollbars that look the same on every OS.">
    <k-section>
      <d-scroll-area class="h-48 w-64 rounded-lg bg-layer-1">
        <ul class="flex flex-col p-2">
          <li v-for="member in members" :key="member" class="px-2 py-1">{{ member }}</li>
        </ul>
      </d-scroll-area>
    </k-section>

    <k-section v-for="type in types" :key="type" :title="`Vertical, type: ${type}`">
      <d-scroll-area :type="type" class="h-48 w-64 rounded-lg bg-layer-1">
        <ul class="flex flex-col p-2">
          <li v-for="member in members" :key="member" class="px-2 py-1">{{ member }}</li>
        </ul>
      </d-scroll-area>
    </k-section>

    <k-section title="Horizontal">
      <d-scroll-area orientation="horizontal" class="w-80 rounded-lg bg-layer-1">
        <div class="flex gap-2 p-3 pb-4">
          <div
            v-for="member in members"
            :key="member"
            class="flex h-16 w-28 shrink-0 items-center justify-center rounded-lg bg-tint"
          >
            {{ member }}
          </div>
        </div>
      </d-scroll-area>
    </k-section>

    <k-section title="Both directions">
      <d-scroll-area orientation="both" type="always" class="h-48 w-80 rounded-lg bg-layer-1">
        <div class="grid w-160 grid-cols-4 gap-2 p-3">
          <div v-for="member in members" :key="member" class="rounded-lg bg-tint p-3">{{ member }}</div>
        </div>
      </d-scroll-area>
    </k-section>
  </k-page>
</template>
