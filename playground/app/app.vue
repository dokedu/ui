<script setup lang="ts">
const appearance = useKitchenTheme()
provide(kitchenThemeKey, appearance)
const { preview, selected, quickOptions } = appearance
function highlight(value?: string) {
  preview.value = quickOptions.value.find((option) => `theme:${option.value}` === value)?.colors
}
const route = useRoute()
const mobileOpen = ref(false)
const searchOpen = ref(false)
const { groups } = useKitchen()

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
          <d-command
            v-model:open="searchOpen"
            shortcut="mod+k"
            title="Search documentation and themes"
            :dim="!preview"
            @highlight="highlight"
          >
            <template #trigger>
              <d-button spread aria-label="Search documentation" class="w-32 sm:w-56">
                <template #leading><d-icon-search /></template>
                <span class="text-neutral-weak">Search…</span>
                <template #trailing><d-kbd :keys="['mod', 'k']" size="sm" class="max-sm:hidden!" /></template>
              </d-button>
            </template>
            <d-command-input placeholder="Search components and themes…" />
            <d-command-list>
              <d-command-group v-for="group in groups" :key="group.title" :heading="group.title">
                <d-command-item
                  v-for="page in group.pages"
                  :key="page.path"
                  :to="page.path"
                  :value="page.path === '/colors' ? 'colors appearance' : undefined"
                  :keywords="[group.title]"
                  >{{ page.title }}</d-command-item
                >
              </d-command-group>
              <d-command-group heading="Change interface theme">
                <d-command-item
                  v-for="option in quickOptions"
                  :key="option.value"
                  :value="`theme:${option.value}`"
                  :keywords="['themes', 'change interface theme', option.label]"
                  @select="appearance.choose(option.value)"
                >
                  <span class="flex items-center gap-2.5">
                    <k-theme-sample :colors="option.colors" />
                    <span class="truncate">{{ option.label }}</span>
                  </span>
                  <template v-if="selected === option.value" #trailing
                    ><d-icon-check class="size-4 text-neutral"
                  /></template>
                </d-command-item>
                <d-command-item to="/colors" value="manage themes">Manage themes…</d-command-item>
              </d-command-group>
            </d-command-list>
            <d-command-empty>No results found.</d-command-empty>
          </d-command>
          <div class="hidden sm:block"><k-theme-switcher /></div>
          <d-drawer v-model:open="mobileOpen">
            <d-drawer-trigger
              ><d-button class="lg:hidden" size="sm" aria-label="Open navigation"
                ><template #leading><d-icon-more-horizontal /></template></d-button
            ></d-drawer-trigger>
            <d-drawer-content side="left" size="sm" title="Dokedu UI">
              <k-theme-switcher class="mb-4" />
              <k-navigation @navigate="mobileOpen = false" />
            </d-drawer-content>
          </d-drawer>
        </div>
      </div>
    </header>
    <div class="flex min-h-0 flex-1">
      <aside class="hidden w-60 shrink-0 lg:flex">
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
