<script setup lang="ts">
import { DIconInbox, DIconSettings, DIconUsers } from "#components"

const selected = ref("design")
const teams = [
  { id: "design", name: "Design", members: 6 },
  { id: "research", name: "Research", members: 3 },
  { id: "support", name: "Support", members: 12 },
]
</script>

<template>
  <k-page title="Hover" description="A hover surface for custom rows and tiles.">
    <k-section>
      <div class="flex w-72 flex-col">
        <d-hover v-for="team in teams" :key="team.id" full-width :active="selected === team.id">
          <button
            type="button"
            class="flex w-full items-center gap-2 px-2.5 py-1.5 text-left text-neutral-strong"
            @click="selected = team.id"
          >
            <span class="flex-1">{{ team.name }}</span>
            <span class="text-xs text-neutral-weak">{{ team.members }}</span>
          </button>
        </d-hover>
      </div>
    </k-section>

    <k-section title="Radius">
      <d-hover v-for="(icon, index) in [DIconInbox, DIconUsers, DIconSettings]" :key="index" radius="rounded-xl">
        <NuxtLink to="/hover" class="flex size-16 items-center justify-center text-neutral-subtle">
          <component :is="icon" />
        </NuxtLink>
      </d-hover>
    </k-section>

    <k-section title="Backgrounds">
      <d-hover background="bg-accent-subtle">
        <button type="button" class="px-3 py-1.5 text-accent">Accent</button>
      </d-hover>
      <d-hover background="bg-danger-subtle">
        <button type="button" class="px-3 py-1.5 text-danger">Danger</button>
      </d-hover>
      <div class="rounded-lg bg-primary p-1">
        <d-hover background="bg-tint-inverse">
          <button type="button" class="px-3 py-1.5 text-on-primary">On primary</button>
        </d-hover>
      </div>
      <d-hover :pressable="false">
        <button type="button" class="px-3 py-1.5 text-neutral-strong">Not pressable</button>
      </d-hover>
    </k-section>
  </k-page>
</template>
