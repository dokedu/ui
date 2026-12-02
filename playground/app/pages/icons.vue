<script setup lang="ts">
import { categories, type Category } from "@dokedu/icons/categories"
import { iconManifest } from "@dokedu/icons/manifest"
import type { Component } from "vue"

// The search bar sticks to the top of the scroll area, so the kitchen's top edge fade stays off here
definePageMeta({ fade: false })

// Thousands of icons: a tile stays an empty box of fixed size until it comes within a screen of the viewport, then renders for good. Icon modules preload a few rows further ahead, so a fast scroll finds them ready.
const iconLoaders = import.meta.glob<Component>("../../../node_modules/@dokedu/icons/vue/icons/*.vue", {
  import: "default",
})
const chevrons = import.meta.glob<Component>("../../../node_modules/@dokedu/icons/nuxt/components/d-chevron/*.vue", {
  import: "default",
  eager: true,
})
const carets = import.meta.glob<Component>("../../../node_modules/@dokedu/icons/nuxt/components/d-caret/*.vue", {
  import: "default",
  eager: true,
})

type Icon = {
  tag: string
  name: string
  icon: Component
  category: Category
  aliases: string[]
  keywords: string[]
  search: string
  preload?: () => Promise<Component>
}
const fileName = (path: string) => path.split("/").at(-1)!.slice(0, -4)
const prefixed = (prefix: string, modules: Record<string, Component>) =>
  Object.fromEntries(Object.entries(modules).map(([path, icon]) => [`${prefix}-${fileName(path)}`, icon]))

// Each tag's name, group, aliases and search keywords, written by mise run icon
const manifest = new Map(iconManifest.map((entry) => [entry.tag, entry]))
const details = (tag: string) => {
  const entry = manifest.get(tag)
  const aliases = entry?.aliases ?? []
  return {
    name: entry?.name ?? tag.replace(/^d-icon-/, ""),
    category: entry?.category ?? "Interface",
    aliases,
    keywords: (entry?.keywords ?? []).map(searchForm),
    search: [tag, ...aliases].join(" "),
  }
}

function lazyIcon(tag: string, load: () => Promise<Component>): Icon {
  let module: Promise<Component> | undefined
  let component: Component | undefined
  const preload = () => (module ??= load())
  return {
    tag,
    ...details(tag),
    preload,
    get icon() {
      return (component ??= markRaw(defineAsyncComponent(preload)))
    },
  }
}

const icons: Icon[] = [
  // vue/icons holds every icon; chevrons and filled carets show once, as their d-chevron-*, d-caret-* tags
  ...Object.entries(iconLoaders)
    .filter(([path]) => manifest.has(`d-icon-${fileName(path)}`))
    .map(([path, load]) => lazyIcon(`d-icon-${fileName(path)}`, load)),
  ...Object.entries({ ...prefixed("d-chevron", chevrons), ...prefixed("d-caret", carets) }).map(([tag, icon]) => ({
    tag,
    ...details(tag),
    icon: markRaw(icon),
  })),
]
  // In page order: by group, then by name, so the flat list's positions match the tiles for preloading
  .sort((a, b) => categories.indexOf(a.category) - categories.indexOf(b.category) || compareIconNames(a.tag, b.tag))

const query = ref("")
const searching = computed(() => query.value.trim().length > 0)

const filtered = computed(() => {
  const search = searchForm(query.value)
  if (!search) return icons
  return icons
    .map((icon) => ({ icon, score: iconRank(icon, search) }))
    .filter((match): match is { icon: Icon; score: number } => match.score !== undefined)
    .sort(
      (a, b) => a.score - b.score || a.icon.tag.length - b.icon.tag.length || compareIconNames(a.icon.tag, b.icon.tag),
    )
    .map((match) => match.icon)
})
// One section per group; a search shows one ranked list instead, so the best match comes first
const sections = computed(() =>
  searching.value
    ? [{ title: "Results", id: "results", icons: filtered.value }]
    : categories
        .map((title) => ({
          title,
          id: sectionAnchor(title),
          icons: filtered.value.filter((icon) => icon.category === title),
        }))
        .filter((section) => section.icons.length),
)

// The search stays reachable at the top of the kitchen's scroll area; once stuck, a fade below it lets tiles slide under
const bar = useTemplateRef("bar")
const stuck = ref(false)
useEventListener(
  kitchenViewport,
  "scroll",
  () => {
    const viewport = kitchenViewport.value
    if (!viewport || !bar.value) return
    stuck.value =
      viewport.scrollTop > 0 && bar.value.getBoundingClientRect().top <= viewport.getBoundingClientRect().top + 1
  },
  { passive: true },
)

// The first screen renders on the server; after that one observer adds tiles as they near the viewport
const firstScreen = 200
const rendered = shallowRef(new Set(icons.slice(0, firstScreen).map((icon) => icon.tag)))
const positions = computed(() => new Map(filtered.value.map((icon, index) => [icon.tag, index])))
const preloadAhead = 400
const grid = useTemplateRef("grid")
// Every tile across the sections, for the observer
const tiles = () => grid.value?.querySelectorAll<HTMLElement>("[data-tag]") ?? []
let observer: IntersectionObserver | undefined

function observeTiles() {
  if (!observer || !grid.value) return
  observer.disconnect()
  for (const tile of tiles()) {
    if (!rendered.value.has(tile.dataset.tag!)) observer.observe(tile)
  }
}

// The kitchen scrolls inside d-scroll-area, which would clip a margin around the window, so its viewport is the root.
// The shell sets it after this page mounts.
onMounted(() =>
  watch(
    kitchenViewport,
    (root) => {
      observer?.disconnect()
      observer = new IntersectionObserver(
        (entries) => {
          const next = new Set(rendered.value)
          for (const entry of entries) {
            if (!entry.isIntersecting) continue
            const tag = (entry.target as HTMLElement).dataset.tag!
            next.add(tag)
            observer?.unobserve(entry.target)
            const index = positions.value.get(tag) ?? 0
            for (const icon of filtered.value.slice(Math.max(0, index - preloadAhead), index + preloadAhead)) {
              void icon.preload?.()
            }
          }
          if (next.size !== rendered.value.size) rendered.value = next
        },
        { root: root ?? null, rootMargin: "100% 0px" },
      )
      observeTiles()
    },
    { immediate: true },
  ),
)
onBeforeUnmount(() => observer?.disconnect())
// A new search starts from its first screen, so clearing it doesn't remount every tile scrolled past before
watch(filtered, (list) => {
  tooltipOpen.value = false
  rendered.value = new Set(list.slice(0, firstScreen).map((icon) => icon.tag))
})
watch(filtered, observeTiles, { flush: "post" })

// One tooltip for the whole grid follows the hovered or focused tile
const tooltipTarget = shallowRef<HTMLElement>()
const tooltipOpen = ref(false)
const { start: openSoon, stop: cancelOpen } = useTimeoutFn(() => (tooltipOpen.value = true), 300, {
  immediate: false,
})
const tileOf = (event: Event) => (event.target as HTMLElement).closest<HTMLElement>("[data-tag]") ?? undefined

function hover(event: PointerEvent) {
  const tile = tileOf(event)
  if (!tile?.querySelector("button")) return
  tooltipTarget.value = tile
  if (!tooltipOpen.value) openSoon()
}
function focus(event: FocusEvent) {
  const tile = tileOf(event)
  if (!tile) return
  cancelOpen()
  tooltipTarget.value = tile
  tooltipOpen.value = true
}
// Clicking a tile selects it and opens the copy bar; the same tile again, Esc or the bar's close button closes it.
// ?icon=<name> opens the page with that icon selected.
const route = useRoute()
const selected = shallowRef<Icon | undefined>(icons.find((icon) => icon.name === route.query.icon))
const copyBar = useTemplateRef("copyBar")
// The panel floats over the page's content column, not the window (which includes the kitchen's navigation): the
// sticky search bar spans that column, so its bounds place it
const column = useElementBounding(bar)
const panelStyle = computed(() =>
  column.width.value ? { left: `${column.left.value + column.width.value / 2}px` } : { visibility: "hidden" as const },
)
const select = (icon: Icon) => (selected.value = selected.value === icon ? undefined : icon)
onKeyStroke("Escape", () => (selected.value = undefined))

function close(event?: FocusEvent) {
  if (event?.relatedTarget instanceof Node && grid.value?.contains(event.relatedTarget)) return
  cancelOpen()
  tooltipOpen.value = false
}
</script>

<template>
  <k-page title="Icons" description="Every icon in the kit, by group.">
    <div
      ref="bar"
      class="sticky top-0 z-10 -mt-3 bg-layer-0 pt-3 pb-1 after:pointer-events-none after:absolute after:inset-x-0 after:top-full after:h-6 after:bg-linear-to-b after:from-(--background-color-layer-0) after:to-transparent after:transition-opacity after:duration-150"
      :class="stuck ? 'after:opacity-100' : 'after:opacity-0'"
    >
      <div class="w-full">
        <d-input v-model="query" v-bind="{ type: 'search', placeholder: 'Filter icons…' }" aria-label="Filter icons">
          <template #leading><d-icon-search /></template>
        </d-input>
      </div>
    </div>
    <d-empty-state v-if="!filtered.length" title="No icons found" description="Try another name.">
      <template #icon><d-icon-search /></template>
    </d-empty-state>
    <div v-else ref="grid" class="flex flex-col gap-10" @pointerleave="close()" @focusout="close">
      <section
        v-for="section in sections"
        :key="section.id"
        class="flex flex-col gap-3"
        @pointerover="hover"
        @focusin="focus"
      >
        <div class="flex items-baseline gap-2">
          <h2 :id="section.id" class="scroll-mt-20 text-lg font-medium tracking-tight text-neutral-strong select-none">
            {{ section.title }}
          </h2>
          <span class="text-sm text-neutral-weak tabular-nums">{{ section.icons.length }}</span>
        </div>
        <div
          class="grid grid-cols-[repeat(auto-fill,3.5rem)] justify-between gap-1 [&>*]:size-14 [&>*]:[contain-intrinsic-size:3.5rem_3.5rem] [&>*]:[content-visibility:auto]"
        >
          <div v-for="icon in section.icons" :key="icon.tag" v-bind="{ 'data-tag': icon.tag }">
            <k-icon-tile
              v-if="rendered.has(icon.tag)"
              :tag="icon.tag"
              :icon="icon.icon"
              :selected="selected === icon"
              @select="select(icon)"
              @copy="copyBar?.copyTag()"
            />
          </div>
        </div>
      </section>
    </div>
    <d-tooltip
      v-if="tooltipTarget"
      :open="tooltipOpen && !!tooltipTarget?.isConnected"
      :reference="tooltipTarget"
      side="bottom"
      :content="tooltipTarget?.dataset.tag?.replace(/^d-(icon-)?/, '')"
      @update:open="tooltipOpen = $event"
    />
    <!-- Room for the copy bar, so it never covers the last row -->
    <div v-if="selected" class="h-36" aria-hidden="true" />
    <Teleport to="body">
      <!-- Slides, scales and fades up from the bottom edge; a transition, so closing mid-way reverses from where it is -->
      <Transition
        enter-active-class="transition-[opacity,translate,scale] duration-200 ease-out-expo motion-reduce:transition-none"
        enter-from-class="translate-y-3 scale-96 opacity-0"
        leave-active-class="transition-[opacity,translate,scale] duration-150 ease-in motion-reduce:transition-none"
        leave-to-class="translate-y-2 scale-98 opacity-0"
      >
        <div v-if="selected" class="fixed bottom-4 z-20 origin-bottom -translate-x-1/2" :style="panelStyle">
          <k-icon-details
            ref="copyBar"
            :tag="selected.tag"
            :name="selected.name"
            :category="selected.category"
            :aliases="selected.aliases"
            :icon="selected.icon"
            @close="selected = undefined"
          />
        </div>
      </Transition>
    </Teleport>
  </k-page>
</template>
