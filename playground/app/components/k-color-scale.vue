<script setup lang="ts">
// One raw Radix scale as a strip of swatches; click a swatch to copy its variable name.
// Only the kitchen reads --radix-* directly (see scripts/lint-custom.ts); components use semantic tokens.
const { name, label, alpha = false } = defineProps<{ name: string; label: string; alpha?: boolean }>()

const steps = Array.from({ length: 12 }, (_, index) => index + 1)
const rows = computed(() => (alpha ? [false, true] : [false]))
const variable = (step: number, translucent = false) => `--radix-${name}-${translucent ? "a" : ""}${step}`

const { copy, copied } = useClipboard({ copiedDuring: 1000 })
const copiedVariable = ref<string>()

function copyStep(step: number, translucent: boolean) {
  copiedVariable.value = variable(step, translucent)
  void copy(copiedVariable.value)
}
</script>

<template>
  <div class="flex gap-4">
    <div class="flex h-10 w-24 shrink-0 items-center">
      <span class="text-sm font-medium text-neutral-strong">{{ label }}</span>
    </div>
    <div class="flex min-w-0 flex-1 flex-col gap-1.5">
      <div v-for="translucent in rows" :key="String(translucent)" class="flex gap-1.5">
        <button
          v-for="step in steps"
          :key="step"
          type="button"
          class="relative h-10 min-w-0 flex-1 rounded-md outline-none transition-[scale,box-shadow] duration-150 ease-out-expo focus-visible:ring-2 focus-visible:ring-focus focus-visible:ring-offset-2 focus-visible:ring-offset-layer-0 motion-safe:hover:scale-108 motion-safe:hover:shadow-lg motion-safe:active:scale-100 motion-reduce:transition-none"
          :aria-label="`Copy ${variable(step, translucent)}`"
          :title="`Click to copy: ${variable(step, translucent)}`"
          @click="copyStep(step, translucent)"
        >
          <span
            v-if="translucent"
            class="absolute inset-0 rounded-[inherit] bg-[repeating-conic-gradient(var(--background-color-layer-2)_0_25%,var(--background-color-tint-strong-solid)_0_50%)] bg-size-[8px_8px]"
            aria-hidden="true"
          />
          <span
            class="absolute inset-0 rounded-[inherit] ring-1 ring-neutral-subtle/60 ring-inset"
            :style="{ backgroundColor: `var(${variable(step, translucent)})` }"
            aria-hidden="true"
          />
          <span
            class="pointer-events-none absolute inset-0 flex items-center justify-center transition-[scale,opacity] duration-150 ease-out-expo motion-reduce:transition-none"
            :class="
              copied && copiedVariable === variable(step, translucent) ? 'scale-100 opacity-100' : 'scale-70 opacity-0'
            "
            aria-hidden="true"
          >
            <span class="flex size-5 items-center justify-center rounded-full text-neutral-strong material-default">
              <d-icon-check class="size-3" />
            </span>
          </span>
        </button>
      </div>
    </div>
    <span class="sr-only" aria-live="polite">{{ copied ? `Copied ${copiedVariable}` : "" }}</span>
  </div>
</template>
