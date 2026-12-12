<script setup lang="ts">
// Rows and cells read density and separator from here through group-data, so they're set once per list.
// `inset` separators leave room on both sides; `menu` packs rows like a menu.
const { density = "comfortable", separator = "inset" } = defineProps<{
  density?: "comfortable" | "compact" | "menu"
  separator?: "inset" | "full" | "none"
}>()
</script>

<template>
  <div
    role="list"
    data-slot="list-items"
    :data-density="density"
    :data-separator="separator"
    class="group/list-items flex min-w-0 flex-col gap-(--list-row-gap) [--list-row-gap:--spacing(0.5)] [--list-row-inset:--spacing(1)]"
    :class="[
      separator === 'inset' ? '[--list-separator-inset:--spacing(3)]' : '[--list-separator-inset:0px]',
      density === 'menu' && '[--list-row-gap:0px] [--list-row-inset:0px]',
    ]"
  >
    <slot />
  </div>
</template>
