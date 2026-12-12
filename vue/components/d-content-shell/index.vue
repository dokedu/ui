<script setup lang="ts">
// The page area next to the sidebar: a raised panel with a header (title or breadcrumb, actions), an optional toolbar
// and footer, and a body that scrolls on its own. #aside splits the body into a list and a detail panel.
//   <d-content-shell title="Members" padded>
//     <template #actions><d-button variant="solid">Invite</d-button></template>
//     <template #toolbar>...</template>
//     ...
//     <template #aside>...</template>
//   </d-content-shell>
// Inside a d-app-shell, the header opens a slot for the sidebar trigger while the sidebar is hidden, and the shell's
// variant decides between a raised panel (`inset`) and a plain area (`flat`).

import { computed, inject } from "vue"

import DScrollArea from "#/components/d-scroll-area/index.vue"
import { sidebarKey } from "#/utils/sidebar"

const {
  title,
  padded = false,
  width = "full",
  insetTop = true,
  scroll = true,
} = defineProps<{
  /** The page's heading; #title replaces it, e.g. with a d-breadcrumb */
  title?: string
  /** Pads the body, for content that doesn't bring its own */
  padded?: boolean
  /** `readable` centers the body at a line length that suits forms and text, e.g. settings */
  width?: "full" | "readable"
  /** Leaves a gap above the panel; off when something sits above it, like a toolbar */
  insetTop?: boolean
  /** False makes the body a plain column that fills the panel, for a page that scrolls its own part, e.g. a long list
   * that loads more as it nears the end, or a log that sticks to the bottom */
  scroll?: boolean
}>()
const slots = defineSlots<{
  default?: () => unknown
  title?: () => unknown
  actions?: () => unknown
  toolbar?: () => unknown
  footer?: () => unknown
  aside?: () => unknown
}>()

const shell = inject(sidebarKey, undefined)
const floating = computed(() => !shell?.open.value)
const flat = computed(() => shell?.variant.value === "flat")
const easing = "duration-160 ease-[cubic-bezier(0.32,0.72,0,1)] motion-reduce:transition-none"
</script>

<template>
  <main
    class="flex min-h-0 w-full min-w-0 flex-1 flex-col bg-layer-0 transition-[padding]"
    :class="[
      easing,
      !flat && 'pr-1.5 pb-1.5 max-md:pl-1.5',
      !flat && insetTop && 'pt-1.5',
      !flat && (!shell || floating) && 'pl-1.5',
    ]"
  >
    <div
      class="@container/content-shell flex min-h-0 w-full min-w-0 flex-1 flex-col overflow-hidden bg-layer-1"
      :class="!flat && 'rounded-lg material-default'"
    >
      <header
        v-if="title || slots.title || slots.actions"
        class="flex h-12 shrink-0 items-center gap-2 border-b border-neutral-subtle px-2"
      >
        <span
          v-if="shell"
          aria-hidden="true"
          class="h-8 shrink-0 transition-[width,margin] max-md:mr-0 max-md:w-8"
          :class="[easing, floating ? 'w-8' : '-mr-2 w-0']"
        />
        <div class="flex min-w-0 flex-1 items-center gap-2">
          <slot name="title">
            <h1 class="min-w-0 truncate px-2 font-medium text-neutral-strong">{{ title }}</h1>
          </slot>
        </div>
        <div v-if="slots.actions" class="flex shrink-0 items-center gap-2"><slot name="actions" /></div>
      </header>
      <div
        v-if="slots.toolbar"
        class="flex min-h-12 shrink-0 flex-wrap items-center gap-2 border-b border-neutral-subtle px-2 py-2"
      >
        <slot name="toolbar" />
      </div>
      <div class="flex min-h-0 flex-1">
        <d-scroll-area v-if="scroll" class="min-w-0 flex-1" viewport-class="overscroll-y-none">
          <div :class="padded && 'px-4 py-6 sm:px-6'">
            <div v-if="width === 'readable'" class="mx-auto w-full max-w-3xl"><slot /></div>
            <slot v-else />
          </div>
        </d-scroll-area>
        <div v-else class="flex min-h-0 min-w-0 flex-1 flex-col" :class="padded && 'px-4 py-6 sm:px-6'">
          <div v-if="width === 'readable'" class="mx-auto flex min-h-0 w-full max-w-3xl flex-1 flex-col"><slot /></div>
          <slot v-else />
        </div>
        <aside
          v-if="slots.aside"
          class="hidden w-(--content-shell-aside-width,22rem) shrink-0 flex-col border-l border-neutral-subtle @2xl/content-shell:flex"
        >
          <d-scroll-area class="flex-1" viewport-class="overscroll-y-none"><slot name="aside" /></d-scroll-area>
        </aside>
      </div>
      <footer
        v-if="slots.footer"
        class="flex min-h-12 shrink-0 items-center gap-2 border-t border-neutral-subtle px-2 py-2"
      >
        <slot name="footer" />
      </footer>
    </div>
  </main>
</template>
