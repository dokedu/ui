<script setup lang="ts">
// Shared navigation for the desktop sidebar and mobile drawer.
type Emits = { navigate: [] }
const emit = defineEmits<Emits>()
const { groups } = useKitchen()
</script>

<template>
  <nav aria-label="Documentation" class="select-none">
    <NuxtLink
      to="/"
      class="flex h-8 items-center rounded-lg px-2 text-sm text-neutral-subtle hover:bg-tint hover:text-neutral-strong"
      exact-active-class="bg-tint text-neutral-strong"
      @click="emit('navigate')"
      >Overview</NuxtLink
    >
    <div v-for="group in groups" :key="group.title" class="mt-5">
      <h2 class="px-2 pb-2 text-xs font-medium text-neutral-weak select-none">{{ group.title }}</h2>
      <ul class="space-y-0.5">
        <li v-for="page in group.pages" :key="page.path">
          <NuxtLink
            :to="page.path"
            class="flex min-h-8 items-center rounded-lg px-2 text-sm text-neutral-subtle hover:bg-tint hover:text-neutral-strong"
            active-class="bg-tint text-neutral-strong"
            @click="emit('navigate')"
            >{{ page.title }}</NuxtLink
          >
        </li>
      </ul>
    </div>
  </nav>
</template>
