<script setup lang="ts">
// Documentation frame with live section links and previous/next navigation.
import KSection from "./k-section.vue"

// `wide` drops the reading width and the section links, for full-size layouts
const { title, description, wide = false } = defineProps<{ title: string; description?: string; wide?: boolean }>()
const route = useRoute()
const { groups } = useKitchen()
const sequence = computed(() => groups.value.flatMap((group) => group.pages))
const index = computed(() => sequence.value.findIndex((page) => page.path === route.path))
const previous = computed(() => sequence.value[index.value - 1])
const next = computed(() => sequence.value[index.value + 1])
useHead({ title: () => `${title} · Dokedu UI` })
</script>

<template>
  <div
    class="grid items-start"
    :class="!wide && '2xl:grid-cols-[minmax(0,1fr)_minmax(0,48rem)_minmax(0,1fr)] 2xl:gap-8'"
  >
    <article class="mx-auto w-full min-w-0" :class="wide ? 'max-w-7xl' : 'max-w-3xl 2xl:col-start-2 2xl:max-w-none'">
      <header class="mb-8 flex flex-col gap-3">
        <h1 class="text-3xl font-medium tracking-tight text-balance text-neutral-strong">{{ title }}</h1>
        <p v-if="description" class="max-w-2xl leading-relaxed text-pretty text-neutral-subtle">{{ description }}</p>
      </header>
      <div class="flex flex-col gap-10"><slot /></div>
      <nav v-if="index >= 0" aria-label="Adjacent pages" class="mt-12 grid grid-cols-2 gap-4">
        <NuxtLink v-if="previous" :to="previous.path" class="flex flex-col gap-1 rounded-lg p-3 hover:bg-tint">
          <span class="text-xs text-neutral-weak">Previous</span
          ><span class="text-sm font-medium text-neutral-strong">{{ previous.title }}</span>
        </NuxtLink>
        <NuxtLink
          v-if="next"
          :to="next.path"
          class="col-start-2 flex flex-col gap-1 rounded-lg p-3 text-right hover:bg-tint"
        >
          <span class="text-xs text-neutral-weak">Next</span
          ><span class="text-sm font-medium text-neutral-strong">{{ next.title }}</span>
        </NuxtLink>
      </nav>
    </article>
    <k-toc v-if="!wide" :sections="collectSections($slots.default?.(), KSection)" />
  </div>
</template>
