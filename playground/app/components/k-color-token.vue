<script setup lang="ts">
// Atlasflow's compact semantic row, using the kit button for keyboard and pointer interaction.
const { utility, description, name, kind } = defineProps<{
  utility: string
  description: string
  name: string
  kind: "bg" | "text" | "border" | "ring"
}>()
const { copy, copied } = useClipboard({ copiedDuring: 1000 })
const translucent = computed(() => kind === "bg" && /^bg-(tint(-subtle|-strong)?|overlay)$/.test(utility))
</script>

<template>
  <d-button
    variant="ghost"
    spread
    class="h-auto! min-h-10 w-full rounded-none! px-0! py-2.5! text-left [&>span[aria-hidden]:first-child]:hidden [&>span]:overflow-visible! [&>span]:px-0! [&>span]:whitespace-normal!"
    :aria-label="`Copy ${utility}`"
    :title="`Click to copy: ${utility}`"
    @click="copy(utility)"
  >
    <span
      class="grid grid-cols-[1.25rem_minmax(0,1fr)] items-center gap-x-3 gap-y-1 sm:grid-cols-[1.25rem_15rem_minmax(0,1fr)]"
    >
      <span class="relative size-5 shrink-0" aria-hidden="true">
        <span
          v-if="translucent"
          class="absolute inset-0 rounded-full bg-[repeating-conic-gradient(var(--background-color-layer-2)_0_25%,var(--background-color-tint-strong-solid)_0_50%)] bg-size-[6px_6px]"
        />
        <span
          class="relative block size-5 rounded-full"
          :class="kind === 'border' || kind === 'ring' ? 'bg-layer-1' : 'ring-1 ring-neutral-subtle ring-inset'"
          :style="
            kind === 'border'
              ? { border: `2px solid var(${name})` }
              : kind === 'ring'
                ? { boxShadow: `0 0 0 2px var(${name})` }
                : { backgroundColor: `var(${name})` }
          "
        />
        <span
          class="pointer-events-none absolute inset-0 flex items-center justify-center text-neutral-strong transition-[scale,opacity] duration-150 ease-out-expo motion-reduce:transition-none"
          :class="copied ? 'scale-100 opacity-100' : 'scale-70 opacity-0'"
        >
          <d-icon-check class="size-3 [filter:drop-shadow(0_1px_0_var(--background-color-layer-1))]" />
        </span>
      </span>
      <span class="break-words font-mono text-sm font-medium text-neutral-strong">{{ utility }}</span>
      <span class="col-start-2 text-sm font-normal text-neutral-subtle sm:col-start-auto">{{ description }}</span>
    </span>
    <span class="sr-only" aria-live="polite">{{ copied ? "Copied" : "" }}</span>
  </d-button>
</template>
