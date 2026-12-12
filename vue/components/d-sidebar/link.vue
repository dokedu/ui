<script setup lang="ts">
// A navigation row. Hover grows a tint in from the edges and pressing insets it, like d-button; the current route
// keeps a stronger one. Active follows the router (nested routes count unless `exact`); `active` forces it for routes
// the router can't match. aria-current is left to NavigationLink unless forced, so a falsy binding never wipes the router's
// own. Without `to` it's a button, for views switched in place or as the trigger of a menu (`as-child`), open while
// its menu is.
//   <d-sidebar-link to="/members" :count="3"><template #leading><d-icon-users /></template>Members</d-sidebar-link>
//   <d-sidebar-link :active="view === 'inbox'" @select="view = 'inbox'">Inbox</d-sidebar-link>
//   <d-dropdown-trigger><d-sidebar-link><template #leading><d-avatar :name="name" /></template>{{ name }}</d-sidebar-link></d-dropdown-trigger>
// One root for both, so a menu trigger can merge its attributes and focus into it.

import { computed } from "vue"
import type { RouteLocationRaw } from "vue-router"

import NavigationLink from "#/navigation-link.vue"

const {
  to,
  count,
  exact = false,
  active = false,
  indicator = false,
  hug = false,
} = defineProps<{
  to?: RouteLocationRaw
  /** A number at the end, e.g. unread items; hidden at 0 */
  count?: number
  /** Only the exact route counts as active, e.g. for a home link */
  exact?: boolean
  active?: boolean
  /** A dot on the icon, e.g. for something new */
  indicator?: boolean
  /** As wide as its content, up to the full row, e.g. for the workspace switcher */
  hug?: boolean
}>()
const emit = defineEmits<{ select: [event: MouseEvent] }>()
defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()

const tag = computed(() => (to === undefined ? "button" : NavigationLink))
const rootAttrs = computed(() =>
  to === undefined
    ? { type: "button", "aria-current": active ? "page" : undefined }
    : {
        to,
        activeClass: exact ? "router-link-active" : "active",
        exactActiveClass: "active",
        ...(active ? { "aria-current": "page" } : {}),
      },
)
</script>

<template>
  <component
    :is="tag"
    v-bind="rootAttrs"
    class="group/link relative flex h-8 min-w-0 items-center rounded-lg p-1 text-sm text-nowrap text-neutral-subtle outline-none select-none hover:text-neutral-strong focus-visible:text-neutral-strong focus-visible:ring-2 focus-visible:ring-focus data-[state=open]:text-neutral-strong [&.active]:text-neutral-strong"
    :class="[hug ? 'w-fit max-w-full' : 'w-full', active && 'active']"
    @click="emit('select', $event)"
  >
    <span
      aria-hidden="true"
      class="pointer-events-none absolute inset-1 rounded-[inherit] bg-tint-subtle opacity-0 transition-[inset,opacity] duration-100 ease-out group-hover/link:inset-0 group-hover/link:bg-tint group-hover/link:opacity-100 group-active/link:bg-tint-strong motion-safe:group-active/link:inset-px group-data-[state=open]/link:inset-0 group-data-[state=open]/link:bg-tint group-data-[state=open]/link:opacity-100 group-[.active]/link:inset-0 group-[.active]/link:bg-tint-strong group-[.active]/link:opacity-100 motion-reduce:transition-none"
    />
    <span class="relative flex w-full min-w-0 items-center gap-1">
      <span
        v-if="$slots.leading"
        aria-hidden="true"
        class="relative flex size-6 shrink-0 items-center justify-center [&>[data-avatar]]:size-5 [&>[data-avatar]]:text-[0.5625rem] [&>svg]:size-4"
      >
        <slot name="leading" />
        <span
          v-if="indicator"
          class="absolute top-0.5 right-0.5 size-1.5 rounded-full bg-accent shadow-[0_0_0_1px_var(--background-color-layer-0)]"
        />
      </span>
      <span class="min-w-0 truncate px-1 text-left" :class="!hug && 'flex-1'"><slot /></span>
      <span v-if="$slots.trailing" class="flex shrink-0 items-center gap-1 px-1 [&>svg]:size-4">
        <slot name="trailing" />
      </span>
      <span v-else-if="count" class="shrink-0 px-1.5 text-xs text-neutral-subtle tabular-nums">{{ count }}</span>
    </span>
  </component>
</template>
