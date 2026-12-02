<script setup lang="ts">
// The icons page's panel for the selected icon: the drawing large on a transparency checkerboard with its real 16px
// size in the corner, its name, group and aliases, and its plain SVG to copy or download (Enter on the selected tile
// copies its tag). The SVG comes from @dokedu/icons' data/svg/, one module per group, loaded on demand.
// A fixed size and overlaid "Copied" label keep the panel still while the selection changes.
import type { Component } from "vue"

const { tag, name, category, aliases, icon } = defineProps<{
  tag: string
  name: string
  category: string
  aliases: string[]
  icon: Component
}>()
const emit = defineEmits<{ close: [] }>()

const svgModules = import.meta.glob<Record<string, string>>("../../../node_modules/@dokedu/icons/data/svg/*.ts", {
  import: "default",
})
const loadSvg = async () =>
  (await svgModules[`../../../node_modules/@dokedu/icons/data/svg/${sectionAnchor(category)}.ts`]?.())?.[tag]
onMounted(() => void loadSvg())

const { copy, copied } = useClipboard({ copiedDuring: 1500 })
// The tag is copied from the tile (Enter), so its "Copied" doesn't show on the SVG button
const last = ref<"tag" | "svg">()
const svgCopied = computed(() => copied.value && last.value === "svg")

async function copySvg() {
  const svg = await loadSvg()
  if (!svg) return
  last.value = "svg"
  await copy(svg)
}
async function download() {
  const svg = await loadSvg()
  if (!svg) return
  const link = document.createElement("a")
  link.href = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }))
  link.download = `${name}.svg`
  link.click()
  URL.revokeObjectURL(link.href)
}

defineExpose({
  copyTag: () => {
    last.value = "tag"
    return copy(`<${tag} />`)
  },
})
</script>

<template>
  <!-- The preview's corners sit concentric in the card's: rounded-2xl outside, minus the p-2, is rounded-lg -->
  <div
    class="flex w-[26rem] max-w-[calc(100vw-2rem)] gap-3 rounded-2xl p-2 text-sm text-neutral material-lg"
    role="region"
    aria-label="Selected icon"
  >
    <div
      class="relative flex size-28 shrink-0 items-center justify-center rounded-lg bg-[repeating-conic-gradient(var(--background-color-tint-subtle-solid)_0_25%,var(--background-color-layer-1)_0_50%)] bg-size-[0.75rem_0.75rem] text-neutral-strong"
    >
      <component :is="icon" class="size-16" aria-hidden="true" />
      <span class="absolute bottom-1.5 left-1.5 flex rounded bg-layer-2 p-0.5">
        <component :is="icon" class="size-4" aria-hidden="true" />
      </span>
    </div>
    <div class="flex min-w-0 flex-1 flex-col py-0.5">
      <div class="flex items-start gap-2">
        <div class="flex min-w-0 flex-1 flex-col gap-0.5 pt-1">
          <p class="truncate font-medium text-neutral-strong" v-bind="{ title: name }">{{ name }}</p>
          <p class="truncate text-xs text-neutral-subtle" v-bind="{ title: [category, ...aliases].join(', ') }">
            {{ category }}<template v-if="aliases.length">, also {{ aliases.join(", ") }}</template>
          </p>
        </div>
        <d-tooltip content="Close">
          <d-button variant="ghost" size="sm" aria-label="Close" @click="emit('close')">
            <template #leading><d-icon-close /></template>
          </d-button>
        </d-tooltip>
      </div>
      <div class="mt-auto flex gap-2">
        <d-button variant="solid" size="sm" class="flex-1" @click="copySvg">
          <span class="grid">
            <span class="col-start-1 row-start-1" :class="svgCopied && 'invisible'">Copy SVG</span>
            <span class="col-start-1 row-start-1 text-center" :class="!svgCopied && 'invisible'">Copied</span>
          </span>
        </d-button>
        <d-button size="sm" class="flex-1" @click="download">
          <template #leading><d-icon-download /></template>
          Download
        </d-button>
      </div>
    </div>
    <span class="sr-only" aria-live="polite">{{ copied ? "Copied" : "" }}</span>
  </div>
</template>
