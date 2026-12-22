<script setup lang="ts">
import { defaultTheme } from "#/utils/theme-colors"
// The Atlasflow kitchen shell, adapted to the shared kit's routes and tokens.
import { DIconMonitor, DIconMoon, DIconSun } from "#components"

const theme = useTheme()
const colors = useThemeColors()
const prefersDark = usePreferredDark()
const active = computed(() => (theme.value === "auto" ? (prefersDark.value ? "dark" : "light") : theme.value))
const saved = useCookie("kitchen-themes", {
  default: () => {
    const old = useCookie<{ light: string; dark: string; name: string; accent: string; contrast: number } | null>(
      "kitchen-colors",
    ).value
    if (!old?.light || !old.dark) return defaultTheme
    const { name, accent, contrast } = old
    return {
      light: { name, accent, contrast, background: old.light },
      dark: { name, accent, contrast, background: old.dark },
    }
  },
  sameSite: "lax",
  maxAge: 31536000,
})
colors.value = saved.value
function updateColors(value: typeof defaultTheme.light) {
  saved.value = { ...saved.value, [active.value]: value }
  colors.value = saved.value
}
const themes = [
  { value: "auto", label: "Auto", icon: DIconMonitor },
  { value: "light", label: "Light", icon: DIconSun },
  { value: "dark", label: "Dark", icon: DIconMoon },
] as const
const route = useRoute()
const mobileOpen = ref(false)
const searchOpen = ref(false)
const { groups } = useKitchen()
function setTheme(value: string) {
  if (value === "auto" || value === "light" || value === "dark") theme.value = value
}

// The window never scrolls, so moving between short and long pages can't shift the layout by a scrollbar's width
const scroller = useTemplateRef("scroller")
watchEffect(() => {
  kitchenViewport.value = scroller.value?.viewport
})
useEventListener(
  kitchenViewport,
  "scroll",
  () => {
    const position = historyPosition()
    if (position !== undefined && kitchenViewport.value)
      kitchenScrollPositions.set(position, kitchenViewport.value.scrollTop)
  },
  { passive: true },
)
</script>

<template>
  <NuxtPage v-if="route.meta.bare" />
  <div v-else class="flex h-dvh flex-col overflow-hidden bg-layer-0">
    <a
      href="#main"
      class="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-lg focus:bg-layer-2 focus:p-3"
      >Skip to content</a
    >
    <header class="z-30 h-16 shrink-0 bg-layer-0">
      <div class="flex h-full items-center justify-between gap-2 px-3 sm:gap-4 sm:px-5">
        <NuxtLink to="/" aria-label="Dokedu UI" class="flex shrink-0 items-center gap-2 text-neutral-strong">
          <k-logo />
          <span class="hidden rounded-md bg-tint px-1.5 py-0.5 min-[380px]:block text-xs text-neutral-subtle">UI</span>
        </NuxtLink>
        <div class="flex items-center gap-2 sm:gap-4">
          <d-command v-model:open="searchOpen" shortcut="mod+k" title="Search documentation">
            <template #trigger>
              <d-button spread aria-label="Search documentation" class="max-sm:size-8! max-sm:justify-center! sm:w-56">
                <template #leading><d-icon-search /></template>
                <span class="hidden text-neutral-weak sm:block">Search…</span>
                <template #trailing><d-kbd :keys="['mod', 'k']" size="sm" class="max-sm:hidden!" /></template>
              </d-button>
            </template>
            <d-command-input placeholder="Search components…" />
            <d-command-list>
              <d-command-group v-for="group in groups" :key="group.title" :heading="group.title">
                <d-command-item
                  v-for="page in group.pages"
                  :key="page.path"
                  :to="page.path"
                  :keywords="[group.title]"
                  >{{ page.title }}</d-command-item
                >
              </d-command-group>
            </d-command-list>
            <d-command-empty>No pages found.</d-command-empty>
          </d-command>
          <k-theme-editor :mode="active" :model-value="saved[active]" @update:model-value="updateColors" />
          <div class="hidden sm:block">
            <d-segmented :model-value="theme" aria-label="Color theme" @update:model-value="setTheme">
              <d-segmented-item v-for="mode in themes" :key="mode.value" :value="mode.value" :aria-label="mode.label">
                <template #leading><component :is="mode.icon" /></template>
              </d-segmented-item>
            </d-segmented>
          </div>
          <d-drawer v-model:open="mobileOpen">
            <d-drawer-trigger
              ><d-button class="lg:hidden" size="sm" aria-label="Open navigation"
                ><template #leading><d-icon-more-horizontal /></template></d-button
            ></d-drawer-trigger>
            <d-drawer-content side="left" size="sm" title="Dokedu UI">
              <d-segmented :model-value="theme" aria-label="Color theme" class="mb-4" @update:model-value="setTheme">
                <d-segmented-item v-for="mode in themes" :key="mode.value" :value="mode.value" :aria-label="mode.label">
                  <template #leading><component :is="mode.icon" /></template>
                </d-segmented-item>
              </d-segmented>
              <k-navigation @navigate="mobileOpen = false" />
            </d-drawer-content>
          </d-drawer>
        </div>
      </div>
    </header>
    <div class="flex min-h-0 flex-1">
      <aside data-theme-sidebar class="hidden w-60 shrink-0 lg:flex">
        <d-scroll-area class="flex-1">
          <div class="px-3 py-8"><k-navigation /></div>
        </d-scroll-area>
      </aside>
      <!-- A page with a sticky bar at the top turns the edge fade off, or the bar would sit in it, half faded -->
      <d-scroll-area ref="scroller" class="min-w-0 flex-1" :fade="route.meta.fade !== false">
        <main id="main" class="min-w-0 px-4 py-8 sm:px-6 sm:py-10">
          <NuxtPage />
        </main>
      </d-scroll-area>
    </div>
  </div>
</template>
