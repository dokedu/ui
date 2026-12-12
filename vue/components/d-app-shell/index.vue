<script setup lang="ts">
// The app's frame: a d-sidebar and a d-content-shell beside it. Nuxt remembers the sidebar in a cookie for SSR.
// Standalone Vue uses local storage. ⌘B or Ctrl+B toggles it. Below md it's a drawer instead.
// `:collapsible="false"` keeps it open without a trigger, e.g. for settings, and leaves the kept state alone.
// `variant="flat"` drops the raised content panel: sidebar and content meet at a line instead.
//   <d-app-shell>
//     <template #sidebar><d-sidebar label="Main">...</d-sidebar></template>
//     <d-content-shell title="Inbox">...</d-content-shell>
//   </d-app-shell>

import { useLocalStorage, onKeyStroke, useMediaQuery, useMounted } from "@vueuse/core"
import { ref, computed, watch, inject, provide, getCurrentInstance, toRef, useId } from "vue"

import DDrawerContent from "#/components/d-drawer/content.vue"
import DDrawer from "#/components/d-drawer/index.vue"
import DResizeHandle from "#/components/d-resize-handle/index.vue"
import DSidebarTrigger from "#/components/d-sidebar/trigger.vue"
import { sidebarCookieKey } from "#/platform"
import { sidebarKey } from "#/utils/sidebar"

const {
  open = undefined,
  persist = "d-sidebar-open",
  shortcut = true,
  label = "Navigation",
  resizable = false,
  minSidebarWidth = 160,
  maxSidebarWidth = 480,
  highlightOnHover = true,
  collapsible = true,
  variant = "inset",
} = defineProps<{
  /** Shows the sidebar; leave unset to keep it in the cookie only */
  open?: boolean
  /** The cookie that keeps the sidebar's state, or false to start open on every load */
  persist?: string | false
  /** Toggles the sidebar on ⌘B or Ctrl+B */
  shortcut?: boolean
  resizable?: boolean
  minSidebarWidth?: number
  maxSidebarWidth?: number
  highlightOnHover?: boolean
  /** Titles the drawer on mobile */
  label?: string
  /** False keeps the sidebar open and hides its trigger; below md it's still a drawer */
  collapsible?: boolean
  /** `inset` raises the content as a panel beside the sidebar; `flat` puts both on one plane with a line between */
  variant?: "inset" | "flat"
}>()
const sidebarWidth = defineModel<number>("sidebarWidth", { default: 256 })
const boundedWidth = computed(() => Math.min(maxSidebarWidth, Math.max(minSidebarWidth, sidebarWidth.value)))
const sidebarId = useId()
// Not defineModel: an unset `open` falls back to the cookie
const emit = defineEmits<{ "update:open": [open: boolean] }>()
defineSlots<{ default?: () => unknown; sidebar?: () => unknown }>()

const useCookie = inject(sidebarCookieKey, undefined)
const local =
  persist === false ? ref(true) : (useCookie?.(persist) ?? useLocalStorage(persist, true, { initOnMounted: true }))
const sidebarOpen = computed({
  get: () => open ?? local.value,
  set: (value) => {
    local.value = value
    emit("update:open", value)
  },
})

const mobileOpen = ref(false)
const mounted = useMounted()
const narrow = useMediaQuery("(max-width: 767.98px)")
const mobile = computed(() => mounted.value && narrow.value)
watch(mobile, (isMobile) => {
  if (!isMobile) mobileOpen.value = false
})
const router = getCurrentInstance()!.appContext.config.globalProperties.$router
watch(
  () => router?.currentRoute.value.fullPath,
  () => (mobileOpen.value = false),
)

const shown = computed({
  get: () => !collapsible || sidebarOpen.value,
  set: (value) => (sidebarOpen.value = value),
})
function toggle() {
  if (mobile.value) mobileOpen.value = !mobileOpen.value
  else if (collapsible) sidebarOpen.value = !sidebarOpen.value
}
provide(sidebarKey, {
  open: shown,
  mobileOpen,
  mobile,
  collapsible: toRef(() => collapsible),
  variant: toRef(() => variant),
  toggle,
})

onKeyStroke(
  (event) => {
    if (!shortcut || event.key.toLowerCase() !== "b" || event.altKey || event.shiftKey) return false
    const apple = /Mac|iPhone|iPad/.test(navigator.platform)
    if (apple ? !event.metaKey || event.ctrlKey : !event.ctrlKey || event.metaKey) return false
    const target = event.target as HTMLElement | null
    return !(target?.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target?.tagName ?? ""))
  },
  (event) => {
    if (event.isComposing || event.repeat) return
    event.preventDefault()
    toggle()
  },
)
</script>

<template>
  <div
    class="relative isolate flex h-full min-h-0 w-full min-w-0 bg-layer-0"
    :style="resizable ? { '--sidebar-width': boundedWidth + 'px' } : undefined"
    v-bind="{ 'data-sidebar': shown ? 'open' : 'closed' }"
  >
    <!-- Centered on the content header, whose top edge and padding differ between the variants -->
    <d-sidebar-trigger
      class="absolute! z-10 transition-[left] duration-160 ease-[cubic-bezier(0.32,0.72,0,1)] motion-reduce:transition-none"
      :class="[
        variant === 'inset' ? 'top-3.5 max-md:left-3.5!' : 'top-2 max-md:left-2!',
        shown ? 'left-[calc(var(--sidebar-width,16rem)-2.5rem)]' : variant === 'inset' ? 'left-3.5' : 'left-2',
        !collapsible && 'md:hidden',
        resizable && shown && 'transition-none!',
      ]"
    />
    <!-- The column shrinks while the sidebar stays its full width at the column's right edge, so it slides out left -->
    <div
      v-if="$slots.sidebar"
      class="relative h-full shrink-0 overflow-hidden transition-[width] duration-160 ease-[cubic-bezier(0.32,0.72,0,1)] motion-reduce:transition-none max-md:hidden"
      :id="sidebarId"
      :class="[resizable && shown && 'transition-none!', shown ? 'w-(--sidebar-width,16rem)' : 'w-0']"
      :inert="!shown"
    >
      <div
        class="absolute inset-y-0 right-0 flex w-(--sidebar-width,16rem)"
        :class="variant === 'flat' && 'border-r border-neutral-subtle'"
      >
        <slot name="sidebar" />
      </div>
    </div>
    <!-- Outside the clipped column so the entire hit area remains reachable. -->
    <div v-if="resizable && shown && $slots.sidebar" class="relative w-0 shrink-0 max-md:hidden">
      <d-resize-handle
        :model-value="boundedWidth"
        :min="minSidebarWidth"
        :max="maxSidebarWidth"
        :label="label"
        :controls="sidebarId"
        :highlight-on-hover="highlightOnHover"
        @update:model-value="sidebarWidth = $event"
      />
    </div>
    <d-drawer v-if="$slots.sidebar" v-model:open="mobileOpen">
      <d-drawer-content side="left" size="sm" :title="label" flush>
        <div data-sidebar-drawer class="flex min-h-0 flex-1 [--sidebar-width:100%]">
          <slot name="sidebar" />
        </div>
      </d-drawer-content>
    </d-drawer>
    <slot />
  </div>
</template>
