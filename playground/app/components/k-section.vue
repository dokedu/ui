<script setup lang="ts">
// One labelled example on a kitchen page. Without a title it's the page's main example: taller, no heading.
// `frame` gives a full-size layout the whole box, at a fixed height (`sm` for a smaller part of one). #actions sits
// at the end of the title row, e.g. a link to the example on its own.
const { title, frame = false } = defineProps<{ title?: string; frame?: boolean | "sm" }>()
const anchor = computed(() => (title ? sectionAnchor(title) : undefined))
</script>

<template>
  <section class="flex flex-col gap-3">
    <div v-if="title || $slots.actions" class="flex items-end justify-between gap-4">
      <div class="flex min-w-0 flex-col gap-0.5">
        <h2
          v-if="title"
          :id="anchor"
          class="scroll-mt-10 text-lg font-medium tracking-tight text-neutral-strong select-none"
        >
          <a :href="`#${anchor}`" class="rounded-sm hover:underline">{{ title }}</a>
        </h2>
      </div>
      <div v-if="$slots.actions" class="flex shrink-0 items-center gap-2"><slot name="actions" /></div>
    </div>
    <div
      v-if="frame"
      class="flex overflow-hidden rounded-xl border border-neutral-subtle bg-layer-0 [&_[data-reka-scroll-area-viewport]]:overscroll-auto!"
      :class="frame === 'sm' ? 'h-96' : 'h-[40rem]'"
    >
      <slot />
    </div>
    <div
      v-else
      class="flex flex-wrap items-center justify-center gap-3 rounded-xl border border-neutral-subtle bg-layer-1 p-6 sm:p-8"
      :class="title ? 'min-h-36' : 'min-h-72'"
    >
      <slot />
    </div>
  </section>
</template>
