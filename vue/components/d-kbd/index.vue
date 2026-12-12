<script setup lang="ts">
// Keycaps for a shortcut: `:keys="['mod', 'k']"` or a slot. Modifier names turn into their symbols; `mod` is ⌘ on
// Apple devices and Ctrl elsewhere.

import { useMounted } from "@vueuse/core"
import { computed } from "vue"

const { keys = [], size = "md" } = defineProps<{ keys?: string[]; size?: "md" | "sm" }>()
defineSlots<{ default?: () => unknown }>()

// The server can't know the platform, so it renders ⌘ and corrects after mount
const mounted = useMounted()
const apple = computed(() => !mounted.value || /Mac|iPhone|iPad/.test(navigator.platform))

const symbols: Record<string, string> = {
  meta: "⌘",
  cmd: "⌘",
  command: "⌘",
  shift: "⇧",
  alt: "⌥",
  option: "⌥",
  ctrl: "⌃",
  control: "⌃",
  enter: "↵",
  return: "↵",
  backspace: "⌫",
  delete: "⌦",
  tab: "⇥",
  escape: "Esc",
  esc: "Esc",
  space: "Space",
  up: "↑",
  down: "↓",
  left: "←",
  right: "→",
  arrowup: "↑",
  arrowdown: "↓",
  arrowleft: "←",
  arrowright: "→",
}

function label(key: string) {
  const lower = key.toLowerCase()
  if (lower === "mod") return apple.value ? "⌘" : "Ctrl"
  return symbols[lower] ?? (key.length === 1 ? key.toUpperCase() : key)
}

const cap = computed(() =>
  size === "md" ? "h-5 min-w-5 px-1 text-xs rounded-md" : "h-4 min-w-4 px-0.5 text-[0.625rem] rounded-sm",
)
</script>

<template>
  <span v-if="keys.length" class="inline-flex items-center gap-0.5">
    <kbd
      v-for="(key, i) in keys"
      :key="i"
      class="inline-flex items-center justify-center bg-tint-subtle font-sans leading-none text-neutral-subtle inset-shadow-border select-none"
      :class="cap"
      >{{ label(key) }}</kbd
    >
  </span>
  <kbd
    v-else
    class="inline-flex items-center justify-center bg-tint-subtle font-sans leading-none text-neutral-subtle inset-shadow-border select-none"
    :class="cap"
    ><slot
  /></kbd>
</template>
