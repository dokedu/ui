<script setup lang="ts">
// A row of heads or cells. It sets the fill (--table-row-tint) and separator color its cells draw. Each row stacks on
// its own, so nothing in it rises above a sticky header. Controls in the row stay above d-table-primary-action, so
// both stay clickable.

import { inject } from "vue"

import { tableSectionKey } from "#/utils/table"

const { selected = false, disabled = false } = defineProps<{ selected?: boolean; disabled?: boolean }>()

const section = inject(tableSectionKey, "body")
const sections = {
  // Lifts above the body rows, so its sticky cells stay on top of what scrolls under them
  header: "z-20 [--table-separator:var(--border-color-neutral-subtle)]",
  body: "[--table-separator:var(--border-color-neutral-subtle)] last:[--table-separator:transparent]",
  footer: "[--table-separator:var(--border-color-neutral-subtle)]",
} as const
</script>

<template>
  <tr
    data-slot="table-row"
    :data-selected="selected || undefined"
    :data-disabled="disabled || undefined"
    :aria-selected="selected || undefined"
    :aria-disabled="disabled || undefined"
    :class="sections[section]"
    class="group/table-row relative isolate data-disabled:text-neutral-weak data-selected:[--table-row-tint:var(--background-color-tint-subtle)] has-[[data-slot=table-primary-action]:not(:disabled)]:hover:[--table-row-tint:var(--background-color-tint-subtle)] has-[[data-slot=table-primary-action]:focus-visible]:[--table-row-tint:var(--background-color-tint-subtle)] data-selected:has-[[data-slot=table-primary-action]:not(:disabled)]:hover:[--table-row-tint:var(--background-color-tint)] [&_:is(a,button,input,select,textarea,[role=button],[role=checkbox],[role=combobox]):not([data-slot=table-primary-action])]:relative [&_:is(a,button,input,select,textarea,[role=button],[role=checkbox],[role=combobox]):not([data-slot=table-primary-action])]:z-20"
  >
    <slot />
  </tr>
</template>
