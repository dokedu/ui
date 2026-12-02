<script setup lang="ts">
// The "On this page" links beside a kitchen page
const { sections } = defineProps<{ sections: KitchenSection[] }>()
</script>

<template>
  <aside
    v-if="sections.length"
    class="sticky top-10 hidden max-h-[calc(100dvh-9rem)] w-40 shrink-0 overflow-y-auto 2xl:col-start-3 2xl:block 2xl:justify-self-end"
  >
    <nav aria-label="On this page">
      <p class="mb-3 text-xs font-medium text-neutral-strong">On this page</p>
      <a
        v-for="section in sections"
        :key="section.id"
        :href="`#${section.id}`"
        class="block border-l border-neutral-subtle py-1.5 pl-3 text-xs text-neutral-subtle hover:border-neutral-strong hover:text-neutral-strong"
        >{{ section.title }}</a
      >
    </nav>
  </aside>
</template>
