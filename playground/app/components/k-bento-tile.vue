<script setup lang="ts">
// One tile of the overview: its content centered on a quiet surface, an optional label (and description) in the
// bottom left corner. Without `to` it's decorative, a live preview with no hover. With `to`, the whole tile links there
// through a stretched link under the content: the content lets clicks through to it, except real controls.
const { label, description, to } = defineProps<{ label?: string; description?: string; to?: string }>()
</script>

<template>
  <div class="group/tile relative flex min-h-52 flex-col overflow-hidden rounded-xl material-default">
    <NuxtLink
      v-if="to"
      :to="to"
      :aria-label="label"
      class="absolute inset-0 rounded-xl outline-none group-hover/tile:bg-tint-subtle focus-visible:ring-2 focus-visible:ring-focus focus-visible:ring-inset"
    />
    <!-- A short label floats in the corner, so the content centers on the whole tile; symmetric vertical padding keeps
         it clear of the label. A label with a description stays in the flow below. -->
    <div
      class="relative flex flex-1 items-center justify-center"
      :class="[
        label && !description ? 'px-6 py-10' : 'p-6',
        to &&
          'pointer-events-none [&_:is(a,button,input,textarea,label,[role=switch],[role=checkbox],[role=slider],[role=grid],[tabindex])]:pointer-events-auto',
      ]"
    >
      <slot />
    </div>
    <div
      v-if="label"
      class="pointer-events-none px-4 pb-3"
      :class="description ? 'relative' : 'absolute bottom-0 left-0'"
    >
      <div v-if="description" class="flex flex-col">
        <p class="font-medium text-neutral-strong">{{ label }}</p>
        <p class="text-neutral-subtle">{{ description }}</p>
      </div>
      <!-- Slides in on hover or keyboard focus; always shown where there's no hover (touch) -->
      <p
        v-else
        class="flex translate-y-1 items-center gap-1 text-xs text-neutral-weak opacity-0 transition-[opacity,translate] duration-200 ease-out-expo group-focus-within/tile:translate-y-0 group-focus-within/tile:opacity-100 group-hover/tile:translate-y-0 group-hover/tile:opacity-100 motion-reduce:translate-y-0 motion-reduce:transition-none [@media(hover:none)]:translate-y-0 [@media(hover:none)]:opacity-100"
      >
        {{ label }}<d-icon-arrow-right class="size-3" />
      </p>
    </div>
  </div>
</template>
