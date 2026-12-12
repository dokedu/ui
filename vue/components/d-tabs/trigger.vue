<script setup lang="ts">
// Styled from d-tabs-list's variant and size, so the look is set once on the list; pill is a d-pill-item

import { TabsTrigger } from "reka-ui"
import { inject } from "vue"

import DButton from "#/components/d-button/index.vue"
import DPillItem from "#/components/d-pill/item.vue"
import { tabsListKey } from "#/utils/tabs"

const { value, disabled = false } = defineProps<{ value: string; disabled?: boolean }>()
const slots = defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()
const list = inject(tabsListKey, { variant: "line" as const, size: "md" as const })
</script>

<template>
  <TabsTrigger v-if="list.variant === 'pill'" :value="value" :disabled="disabled" as-child>
    <d-pill-item>
      <template v-if="slots.leading" #leading><slot name="leading" /></template>
      <template v-if="slots.default" #default><slot /></template>
      <template v-if="slots.trailing" #trailing><slot name="trailing" /></template>
    </d-pill-item>
  </TabsTrigger>
  <TabsTrigger v-else-if="list.variant === 'plain'" :value="value" :disabled="disabled" as-child>
    <d-button variant="ghost" :size="list.size" :disabled="disabled">
      <template v-if="slots.leading" #leading><slot name="leading" /></template>
      <template v-if="slots.default" #default><slot /></template>
      <template v-if="slots.trailing" #trailing><slot name="trailing" /></template>
    </d-button>
  </TabsTrigger>
  <TabsTrigger
    v-else
    :value="value"
    :disabled="disabled"
    class="relative mb-1 inline-flex cursor-default items-center justify-center gap-1.5 rounded-lg px-2 text-sm text-nowrap text-neutral-subtle outline-none select-none after:pointer-events-none after:absolute after:inset-x-0 after:-bottom-[5.5px] after:h-0.5 after:rounded-full hover:bg-tint hover:text-neutral-strong focus-visible:ring-2 focus-visible:ring-focus data-disabled:pointer-events-none data-disabled:opacity-40 data-[state=active]:text-neutral-strong not-group-data-animated/tabs-list:data-[state=active]:after:bg-primary group-data-[size=md]/tabs-list:h-8 group-data-[size=sm]/tabs-list:h-7"
  >
    <span v-if="slots.leading" class="flex shrink-0 items-center [&>svg]:size-4"><slot name="leading" /></span>
    <slot />
    <span v-if="slots.trailing" class="flex shrink-0 items-center text-neutral-weak"><slot name="trailing" /></span>
  </TabsTrigger>
</template>
