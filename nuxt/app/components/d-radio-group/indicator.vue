<script setup lang="ts">
// The radio circle shared by d-radio-group-item and d-radio-group-card; it follows the reka item marked group/radio
</script>

<template>
  <span
    aria-hidden="true"
    class="relative flex size-4 shrink-0 rounded-full bg-neutral-subtle transition-[background-color,scale] duration-150 ease-out group-enabled/radio:group-hover/radio:bg-neutral group-enabled/radio:group-active/radio:scale-90 group-data-[state=checked]/radio:bg-primary group-enabled/radio:group-data-[state=checked]/radio:group-hover/radio:bg-primary group-aria-invalid/radio:group-data-[state=unchecked]/radio:bg-danger group-aria-invalid/radio:ring-2 group-aria-invalid/radio:ring-danger-subtle motion-reduce:transition-none"
  >
    <span
      class="absolute inset-px rounded-full bg-layer-2 transition-[scale] duration-200 ease-out-expo group-data-[state=checked]/radio:scale-[0.43] motion-reduce:transition-none"
    />
  </span>
</template>
