<script setup lang="ts">
// A slash by default; pass another icon in the slot, e.g. d-chevron-right. d-breadcrumb gives it a hidden <li>.
</script>

<template>
  <span class="flex items-center text-neutral-weak select-none">
    <slot>
      <svg
        xmlns="http://www.w3.org/2000/svg"
        width="18"
        height="18"
        viewBox="0 0 18 18"
        fill="none"
        stroke="currentColor"
        stroke-width="1.5"
        stroke-linecap="round"
        focusable="false"
        aria-hidden="true"
        class="size-3.5 opacity-60"
      >
        <line x1="11.75" y1="2.75" x2="6.25" y2="15.25" />
      </svg>
    </slot>
  </span>
</template>
