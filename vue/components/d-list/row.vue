<script setup lang="ts">
// The separator is drawn under the row, centered in the gap, so hover and selection fills never cover it. Controls
// inside the row stay above d-list-primary-action, so both stay clickable.
const { selected = false } = defineProps<{ selected?: boolean }>()
</script>

<template>
  <div
    role="listitem"
    data-slot="list-row"
    :data-selected="selected || undefined"
    class="group/list-row @container/list-row relative isolate mx-[var(--list-row-inset,0px)] flex w-[calc(100%-var(--list-row-inset,0px)*2)] min-w-0 items-center gap-3 rounded-lg px-3 py-3 text-left text-sm text-neutral-strong after:pointer-events-none after:absolute after:inset-x-(--list-separator-inset) after:bottom-[calc(-0.5px-var(--list-row-gap,0px)/2)] after:border-b after:border-neutral-subtle last:after:hidden group-data-[density=compact]/list-items:min-h-10 group-data-[density=compact]/list-items:py-1 group-data-[density=menu]/list-items:min-h-8 group-data-[density=menu]/list-items:gap-2.5 group-data-[density=menu]/list-items:px-2 group-data-[density=menu]/list-items:py-1 group-data-[separator=none]/list-items:after:hidden has-[[data-slot=list-cell]]:gap-0 has-[[data-slot=list-cell]]:p-0 group-data-[density=compact]/list-items:has-[[data-slot=list-cell]]:p-0 group-data-[density=menu]/list-items:has-[[data-slot=list-cell]]:p-0 [&_:is(a,button,input,select,textarea,[role=button],[role=combobox]):not([data-slot=list-primary-action])]:z-20"
  >
    <slot />
    <span
      aria-hidden="true"
      class="pointer-events-none absolute inset-0 -z-1 hidden rounded-lg group-data-selected/list-row:block group-data-selected/list-row:bg-tint-subtle group-has-[[data-slot=list-primary-action]:not(:disabled)]/list-row:block group-has-[[data-slot=list-primary-action]]/list-row:group-hover/list-row:bg-tint-subtle group-has-[[data-slot=list-primary-action]:focus-visible]/list-row:bg-tint-subtle group-has-[[data-slot=list-primary-action]:focus-visible]/list-row:ring-2 group-has-[[data-slot=list-primary-action]:focus-visible]/list-row:ring-focus group-has-[[data-slot=list-primary-action]:focus-visible]/list-row:ring-inset"
    />
  </div>
</template>
