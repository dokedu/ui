<script setup lang="ts">
// One step in a d-breadcrumb, drawn in the exact box of a ghost d-button: a link with `to`, plain text without, and
// strong text for the current page. Inside a reka-ui trigger it renders a <button> (the trigger's aria-haspopup
// tells it), so an item can be a switcher:
//   <d-dropdown>
//     <d-dropdown-trigger>
//       <d-breadcrumb-item>All projects<template #trailing><d-chevron-up-down /></template></d-breadcrumb-item>
//     </d-dropdown-trigger>
//     <d-dropdown-content>...</d-dropdown-content>
//   </d-dropdown>
// d-breadcrumb wraps it in the <li>, so the item itself is the trigger's element and gets focus back on close.

import { useCurrentElement } from "@vueuse/core"
import { computed, inject, onBeforeUnmount, useAttrs, useSlots, useId } from "vue"
import type { RouteLocationRaw } from "vue-router"

import NavigationLink from "#/navigation-link.vue"
import { type BreadcrumbEntry, breadcrumbKey } from "#/utils/breadcrumb"
import { buttonStyles } from "#/utils/button-styles"

const { to, current = false } = defineProps<{
  /** Omit for an item that isn't a link */
  to?: RouteLocationRaw
  /** The page you're on: stronger text and aria-current */
  current?: boolean
}>()

const slots = defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()
const attrs = useAttrs()

const breadcrumb = inject(breadcrumbKey, undefined)
const el = useCurrentElement()

// The "…" menu renders the item's slots when it doesn't fit
const entry: BreadcrumbEntry = {
  id: useId(),
  el,
  get to() {
    return current ? undefined : to
  },
  slots: useSlots(),
}
const unregister = breadcrumb?.register(entry)
onBeforeUnmount(() => unregister?.())

const size = computed(() => breadcrumb?.size.value ?? "md")

// Links and triggers render the ghost button's surface layer (and its press) as their first child
const classes = computed(() => {
  const interactive =
    attrs["aria-haspopup"] !== undefined || attrs.onClick !== undefined || (to !== undefined && !current)
  return [
    buttonStyles.base,
    buttonStyles.box(size.value, { leading: !!slots.leading, trailing: !!slots.trailing }),
    "min-w-0 max-w-full",
    current ? "text-neutral-strong" : interactive ? buttonStyles.ghostText.neutral : "text-neutral-subtle",
  ]
})
</script>

<template>
  <button
    v-if="$attrs['aria-haspopup'] !== undefined || ($attrs.onClick !== undefined && !current)"
    type="button"
    :aria-current="current ? 'page' : undefined"
    :data-current="current || undefined"
    :class="classes"
  >
    <span aria-hidden="true" :class="[buttonStyles.surface, buttonStyles.ghost.neutral]" />
    <span v-if="slots.leading" :class="buttonStyles.slot[size]"><slot name="leading" /></span>
    <span :class="[buttonStyles.label, 'truncate']"><slot /></span>
    <span v-if="slots.trailing" :class="buttonStyles.slot[size]"><slot name="trailing" /></span>
  </button>
  <NavigationLink v-else-if="to !== undefined && !current" :to="to" :class="classes">
    <span aria-hidden="true" :class="[buttonStyles.surface, buttonStyles.ghost.neutral]" />
    <span v-if="slots.leading" :class="buttonStyles.slot[size]"><slot name="leading" /></span>
    <span :class="[buttonStyles.label, 'truncate']"><slot /></span>
    <span v-if="slots.trailing" :class="buttonStyles.slot[size]"><slot name="trailing" /></span>
  </NavigationLink>
  <span v-else :aria-current="current ? 'page' : undefined" :data-current="current || undefined" :class="classes">
    <span v-if="slots.leading" :class="buttonStyles.slot[size]"><slot name="leading" /></span>
    <span :class="[buttonStyles.label, 'truncate']"><slot /></span>
    <span v-if="slots.trailing" :class="buttonStyles.slot[size]"><slot name="trailing" /></span>
  </span>
</template>
