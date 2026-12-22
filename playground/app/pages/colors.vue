<script setup lang="ts">
import { colorGroups } from "~/utils/color-tokens"

const scales = [
  { name: "gray", label: "Gray", alpha: true },
  { name: "blue", label: "Blue" },
  { name: "purple", label: "Purple" },
  { name: "red", label: "Red" },
  { name: "green", label: "Green" },
  { name: "amber", label: "Amber" },
  { name: "orange", label: "Orange" },
  { name: "teal", label: "Teal" },
]
</script>

<template>
  <k-page title="Colors" description="Surfaces, text, borders and status colors adapt to the selected theme.">
    <section class="space-y-3">
      <h2 id="scales" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">Reference scales</h2>
      <div class="space-y-3">
        <k-color-scale v-for="scale in scales" :key="scale.label" v-bind="scale" />
      </div>
    </section>
    <section v-for="group in colorGroups" :key="group.id" class="space-y-3">
      <h2 :id="group.id" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">{{ group.title }}</h2>
      <div class="divide-y divide-neutral-subtle">
        <k-color-token v-for="token in group.tokens" :key="token.utility" v-bind="token" />
      </div>
    </section>
  </k-page>
</template>
