<script setup lang="ts">
import { colorGroups } from "~/utils/color-tokens"
</script>

<template>
  <k-page title="Colors & themes" description="Surfaces, text, borders and status colors adapt to the selected theme.">
    <k-section class="[&>div]:min-h-0 [&>div]:p-4 sm:[&>div]:p-6"><k-theme-editor /></k-section>
    <section v-for="group in colorGroups" :key="group.id" class="space-y-3">
      <h2 :id="group.id" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">{{ group.title }}</h2>
      <div class="divide-y divide-neutral-subtle">
        <k-color-token v-for="token in group.tokens" :key="token.utility" v-bind="token" />
      </div>
    </section>
  </k-page>
</template>
