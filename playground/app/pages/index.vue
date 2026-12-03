<script setup lang="ts">
// The kitchen's start screen: live components and the foundations in a bento grid, then every page by group
const { groups } = useKitchen()
useHead({ title: "Dokedu UI" })

const theme = useTheme()
const setTheme = (value: string) => {
  if (value === "auto" || value === "light" || value === "dark") theme.value = value
}
const workspace = ref("")
const notify = ref(true)
const archived = ref(false)
// The team
const { baseURL } = useRuntimeConfig().app
const people = [
  { name: "Aaron Mahlke", src: `${baseURL}avatars/aaronmahlke.jpg` },
  { name: "Tom Härter", src: `${baseURL}avatars/tomhaerter.jpg` },
  { name: "Felix Hromadko", src: `${baseURL}avatars/felixhromadko.jpg` },
]

// Every class written out so Tailwind finds it
// The tones, every class written out so Tailwind finds it
const toneFills = ["bg-neutral", "bg-accent", "bg-purple", "bg-danger", "bg-warn", "bg-success"]
const sampleIcons = [
  { name: "inbox", icon: resolveComponent("d-icon-inbox") },
  { name: "calendar", icon: resolveComponent("d-icon-calendar") },
  { name: "users", icon: resolveComponent("d-icon-users") },
  { name: "settings", icon: resolveComponent("d-icon-settings") },
  { name: "search", icon: resolveComponent("d-icon-search") },
  { name: "bell", icon: resolveComponent("d-icon-bell") },
  { name: "folder", icon: resolveComponent("d-icon-folder") },
  { name: "sparkles", icon: resolveComponent("d-icon-sparkles") },
  { name: "star", icon: resolveComponent("d-icon-star") },
  { name: "heart", icon: resolveComponent("d-icon-heart") },
  { name: "mail", icon: resolveComponent("d-icon-mail") },
  { name: "image", icon: resolveComponent("d-icon-image") },
  { name: "music", icon: resolveComponent("d-icon-music") },
  { name: "camera", icon: resolveComponent("d-icon-camera") },
  { name: "globe", icon: resolveComponent("d-icon-globe") },
  { name: "lock", icon: resolveComponent("d-icon-lock") },
  { name: "cloud", icon: resolveComponent("d-icon-cloud") },
  { name: "link", icon: resolveComponent("d-icon-link") },
  { name: "tag", icon: resolveComponent("d-icon-tag") },
  { name: "trash", icon: resolveComponent("d-icon-trash") },
  { name: "clock", icon: resolveComponent("d-icon-clock") },
  { name: "chart-bar", icon: resolveComponent("d-icon-chart-bar") },
  { name: "map-pin", icon: resolveComponent("d-icon-map-pin") },
  { name: "home", icon: resolveComponent("d-icon-home") },
  { name: "bookmark", icon: resolveComponent("d-icon-bookmark") },
  { name: "flag", icon: resolveComponent("d-icon-flag") },
  { name: "gift", icon: resolveComponent("d-icon-gift") },
  { name: "code", icon: resolveComponent("d-icon-code") },
  { name: "layers", icon: resolveComponent("d-icon-layers") },
  { name: "send", icon: resolveComponent("d-icon-send") },
]
// Three rows of icons for the icons preview, each starting further along the list
const iconRows = [0, 10, 20].map((start) => [...sampleIcons.slice(start), ...sampleIcons.slice(0, start)].slice(0, 10))
// A few icons picked out in the accent color
const highlighted = new Set(["calendar", "sparkles", "globe", "map-pin", "layers"])

const foundations = [
  {
    to: "/colors",
    title: "Colors",
    description: "Semantic tokens that switch with the theme.",
  },
  {
    to: "/typography",
    title: "Typography",
    description: "Inter for text, JetBrains Mono for code.",
  },
  { to: "/icons", title: "Icons", description: "Over 2,000 icons, drawn on one grid." },
  { to: "/shadows", title: "Shadows", description: "Depth for cards, menus and dialogs." },
]
</script>

<template>
  <!-- Container queries, not viewport breakpoints: the kitchen's navigation takes part of the window -->
  <div class="@container mx-auto flex w-full max-w-6xl flex-col gap-16">
    <!-- Live components, each on its own tile around the name -->
    <section aria-label="Components" class="grid grid-flow-dense gap-1 @lg:grid-cols-2 @[54rem]:grid-cols-4">
      <div
        class="relative flex min-h-80 flex-col items-center justify-center gap-8 overflow-hidden rounded-xl material-default p-8 text-center @lg:col-span-2 @[54rem]:col-start-2 @[54rem]:row-span-2 @[54rem]:row-start-1"
      >
        <k-icon-grid class="pointer-events-none absolute inset-0" />
        <div class="relative flex items-center gap-4 text-neutral-strong">
          <k-logo mark class="size-12 sm:size-14" />
          <h1 class="translate-y-[0.07em] text-5xl font-semibold tracking-tight sm:text-6xl">Dokedu UI</h1>
        </div>
        <d-segmented class="relative" :model-value="theme" aria-label="Theme" @update:model-value="setTheme">
          <d-segmented-item value="auto">Auto</d-segmented-item>
          <d-segmented-item value="light">Light</d-segmented-item>
          <d-segmented-item value="dark">Dark</d-segmented-item>
        </d-segmented>
      </div>

      <k-bento-tile>
        <div class="w-full max-w-56">
          <d-input v-model="workspace" placeholder="Workspace name" aria-label="Workspace name" />
        </div>
      </k-bento-tile>

      <k-bento-tile>
        <div class="flex flex-col items-center gap-3">
          <d-button variant="solid">
            Get started
            <template #trailing><d-icon-arrow-right /></template>
          </d-button>
          <d-button>Read the docs</d-button>
        </div>
      </k-bento-tile>

      <k-bento-tile>
        <div class="flex items-center gap-4">
          <d-checkbox v-model="notify" aria-label="Notify" />
          <d-switch v-model="archived" aria-label="Archived" />
        </div>
      </k-bento-tile>

      <k-bento-tile>
        <d-avatar-group size="lg" :overflow="12">
          <d-avatar v-for="person in people" :key="person.name" size="lg" :name="person.name" :src="person.src" />
        </d-avatar-group>
      </k-bento-tile>

      <!-- The foundations, each with a preview, two columns wide -->
      <k-bento-tile
        v-for="item in foundations"
        class="@[54rem]:col-span-2"
        :key="item.to"
        :to="item.to"
        :label="item.title"
        :description="item.description"
      >
        <div v-if="item.to === '/colors'" class="flex w-full max-w-sm justify-between" aria-hidden="true">
          <span
            v-for="fill in toneFills"
            :key="fill"
            class="flex size-12 items-center justify-center rounded-full border border-neutral-subtle"
          >
            <span class="size-6 rounded-full" :class="fill" />
          </span>
        </div>
        <div
          v-else-if="item.to === '/typography'"
          class="flex items-baseline gap-6 text-6xl leading-none text-neutral-weak"
          aria-hidden="true"
        >
          <!-- Inter's metrics as dashed guides: hung from a zero-size box sitting on the real baseline, then raised by
               the cap height (0.727em) and x-height (0.546em), so they line up whatever the line box does -->
          <span class="relative font-medium tracking-tight">
            <span class="relative inline-block size-0 align-baseline">
              <span
                v-for="guide in ['-top-[0.727em]', '-top-[0.546em]', '-top-px']"
                :key="guide"
                class="absolute -left-[0.75em] w-[4.7em] border-t border-dashed border-neutral-strong [mask-image:linear-gradient(to_right,transparent,black_25%,black_75%,transparent)]"
                :class="guide"
              />
            </span>
            <span class="relative text-accent">A</span><span class="relative">a</span>
          </span>
          <span class="relative font-mono">Aa</span>
        </div>
        <!-- A grid of icons spread across the tile -->
        <div
          v-else-if="item.to === '/icons'"
          class="flex w-full max-w-md flex-col gap-5 text-neutral-subtle"
          aria-hidden="true"
        >
          <div v-for="(row, index) in iconRows" :key="index" class="flex justify-between">
            <component
              :is="sample.icon"
              v-for="sample in row"
              :key="sample.name"
              class="size-4 shrink-0"
              :class="highlighted.has(sample.name) && 'text-accent'"
            />
          </div>
        </div>
        <div v-else class="flex items-center gap-3" aria-hidden="true">
          <span class="size-10 rounded-lg material-default" />
          <span class="size-12 rounded-xl material-lg" />
          <span class="size-14 rounded-xl material-xl" />
        </div>
      </k-bento-tile>
    </section>

    <!-- Every page, so nothing hides behind the tiles -->
    <section class="flex flex-col gap-6">
      <h2 class="text-lg font-medium tracking-tight text-neutral-strong select-none">All components</h2>
      <div class="columns-2 gap-6 @2xl:columns-3 @4xl:columns-5">
        <nav
          v-for="group in groups"
          :key="group.title"
          :aria-label="group.title"
          class="mb-8 flex break-inside-avoid flex-col gap-2"
        >
          <h3 :id="sectionAnchor(group.title)" class="text-xs font-medium text-neutral-subtle">{{ group.title }}</h3>
          <NuxtLink
            v-for="page in group.pages"
            :key="page.path"
            :to="page.path"
            class="w-fit text-neutral hover:text-neutral-strong"
            >{{ page.title }}</NuxtLink
          >
        </nav>
      </div>
    </section>
  </div>
</template>
