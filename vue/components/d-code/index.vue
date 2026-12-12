<script setup lang="ts">
// Monospace text: a block for commands, config and output, or `inline` inside running text. Pass the text as `code`
// or in the slot. `copyable` adds a copy button to a block, `wrap` breaks long lines instead of scrolling.
// `line-numbers` and `highlight` (1-based line numbers) work on `code`, since slot content can't be split into lines.
// `highlight-tone` colors highlighted lines, `accent` by default.
//
//   <d-code code="npm install" copyable />
//   <d-code :code="config" line-numbers :highlight="[3]" />
//   Run <d-code inline>mise run dev</d-code> to start.

import { useClipboard } from "@vueuse/core"
import { computed, useTemplateRef } from "vue"

import DButton from "#/components/d-button/index.vue"
import DScrollArea from "#/components/d-scroll-area/index.vue"
import DIconCheck from "#icons/check"
import DIconCopy from "#icons/copy"

const {
  code,
  inline = false,
  copyable = false,
  wrap = false,
  lineNumbers = false,
  highlight = [],
  highlightTone = "accent",
  copyLabel = "Copy",
  copiedLabel = "Copied",
} = defineProps<{
  code?: string
  inline?: boolean
  copyable?: boolean
  wrap?: boolean
  lineNumbers?: boolean
  highlight?: number[]
  highlightTone?: "accent" | "neutral" | "danger" | "success" | "warning" | "info" | "purple"
  copyLabel?: string
  copiedLabel?: string
}>()
defineSlots<{ default?: () => unknown }>()

const pre = useTemplateRef("pre")
const { copy, copied } = useClipboard({ legacy: true })

// Slot content has no string to copy, so read what the block shows
function copyCode() {
  copy(code ?? pre.value?.textContent ?? "")
}

// Split only when a line needs its own row; a trailing newline doesn't start another line
const lines = computed(() =>
  code !== undefined && (lineNumbers || highlight.length) ? code.replace(/\n$/, "").split("\n") : undefined,
)
const highlighted = computed(() => new Set(highlight))
// Numbers sit in a column as wide as the longest one, so the code doesn't shift at line 10 or 100
const numberWidth = computed(() => `${String(lines.value?.length ?? 0).length}ch`)
const side = computed(() => ["pl-4", copyable ? "pr-11" : "pr-4"])
// A highlight is the tone's subtle fill with a 2px bar in its strong edge color. The bar is a pseudo element over the
// box's edge, so it takes no space and the text stays put. The row stops 1px short on the right so the edge stays
// visible there. Its line numbers take the tone's text color, so the number column marks the line too.
const tones = {
  accent: { row: "bg-accent-subtle before:bg-(--border-color-accent-strong)", number: "text-accent" },
  // bg-neutral-subtle is a solid gray that reads heavier than the other tones' subtle fills; the tint matches them
  neutral: { row: "bg-tint before:bg-(--border-color-neutral-strong)", number: "text-neutral-subtle" },
  danger: { row: "bg-danger-subtle before:bg-(--border-color-danger-strong)", number: "text-danger" },
  success: { row: "bg-success-subtle before:bg-(--border-color-success-strong)", number: "text-success" },
  warning: { row: "bg-warn-subtle before:bg-(--border-color-warn-strong)", number: "text-warn" },
  info: { row: "bg-info-subtle before:bg-(--border-color-info-strong)", number: "text-info" },
  purple: { row: "bg-purple-subtle before:bg-(--border-color-purple-strong)", number: "text-purple" },
} as const
const highlightClass = computed(() => [
  "relative mr-px before:absolute before:inset-y-0 before:left-0 before:w-0.5",
  tones[highlightTone].row,
])
</script>

<template>
  <code
    v-if="inline"
    class="rounded-md bg-tint-subtle px-1 py-0.5 font-mono text-[0.875em] text-neutral-strong inset-shadow-border"
    ><slot>{{ code }}</slot></code
  >
  <div
    v-else
    class="relative flex min-w-0 flex-col overflow-hidden rounded-lg material-default [--material-edge:transparent]"
  >
    <!-- No comment above this element: it would make the root a fragment, and classes from the app wouldn't land.
         A max height on the block (`class="max-h-64"`) makes it scroll. -->
    <!-- The edge is drawn inside the box, under the content, instead of the material's outer ring: the scroll area
         clips to the box, and a highlight's bar has to lie on the edge, not next to it -->
    <span aria-hidden="true" class="pointer-events-none absolute inset-0 rounded-[inherit] inset-shadow-border" />
    <!-- Code is read, then scrolled, so the bars show on hover to hint at what's cut off -->
    <d-scroll-area type="hover" :orientation="wrap ? 'vertical' : 'both'" class="rounded-[inherit]">
      <!-- Monospace runs wide, so blocks use text-xs to fit a usual line length. The line height already adds space
           above and below the glyphs, so the sides get more padding (px-4) than the top and bottom (py-3) to look even.
           With rows, each row carries the side padding so a highlight reaches both edges -->
      <pre
        ref="pre"
        tabindex="0"
        class="min-w-full py-3 font-mono text-xs leading-5 text-neutral-strong outline-none focus-visible:ring-2 focus-visible:ring-focus focus-visible:ring-inset"
        :class="[wrap ? 'whitespace-pre-wrap wrap-break-word' : 'w-max whitespace-pre', !lines && side]"
      ><code v-if="lines" class="block"><span
          v-for="(line, i) in lines"
          :key="i"
          class="flex"
          :class="[side, highlighted.has(i + 1) && highlightClass]"
        ><span
            v-if="lineNumbers"
            class="mr-4 shrink-0 text-right select-none"
            :class="highlighted.has(i + 1) ? tones[highlightTone].number : 'text-neutral-weak'"
            :style="{ width: numberWidth }"
          >{{ i + 1 }}</span><span class="min-w-0">{{ line || " " }}</span></span></code><code v-else><slot>{{ code }}</slot></code></pre>
    </d-scroll-area>
    <!-- A wrapper places the button, since d-button positions itself (relative) for its overlays. top-2 centers it
         on a single line block and on the first line of a longer one -->
    <span v-if="copyable" class="absolute top-2 right-2">
      <d-button variant="ghost" size="sm" :aria-label="copied ? copiedLabel : copyLabel" @click="copyCode()">
        <template #leading><d-icon-check v-if="copied" /><d-icon-copy v-else /></template>
      </d-button>
    </span>
  </div>
</template>
