<script setup lang="ts">
// Joins related buttons into one row (text alignment, prev/next, a split action):
//   <d-button-group aria-label="Alignment">
//     <d-button>Left</d-button>
//     <d-button>Center</d-button>
//     <d-button>Right</d-button>
//   </d-button-group>
// Only the outer corners stay round. Outline buttons share one edge drawn by the group, with a hairline between them.
</script>

<template>
  <div
    role="group"
    data-outline-layer="2"
    class="isolate inline-flex w-fit items-center rounded-lg has-[>[data-variant=outline]]:material-default [&>*]:relative [&>*:not(:first-child)]:-ml-px [&>*:focus-visible]:z-10 [&>*:not(:first-child)]:rounded-l-none [&>*:not(:last-child)]:rounded-r-none [&>*>span[aria-hidden]:first-child]:inset-0! [&>[data-variant=outline]>span[aria-hidden]:first-child]:shadow-none [&>*:not(:first-child)]:before:absolute [&>*:not(:first-child)]:before:left-0 [&>*:not(:first-child)]:before:w-px [&>[data-variant=outline]:not(:first-child)]:before:inset-y-0 [&>[data-variant=outline]:not(:first-child)]:before:bg-(--shadow-ring-color) [&>[data-variant=solid]:not(:first-child)]:before:inset-y-1.5 [&>[data-variant=solid]:not(:first-child)]:before:bg-current [&>[data-variant=solid]:not(:first-child)]:before:opacity-25"
  >
    <slot />
  </div>
</template>
