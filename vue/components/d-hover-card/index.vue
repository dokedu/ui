<script setup lang="ts">
// A preview card that opens while hovering a link or name (a person, a team), on reka-ui's HoverCard. It's for
// sighted mouse users only, so never put anything there that isn't reachable another way.
//   <d-hover-card>
//     <d-hover-card-trigger><nuxt-link to="/team">Design team</nuxt-link></d-hover-card-trigger>
//     <d-hover-card-content>...</d-hover-card-content>
//   </d-hover-card>

import { HoverCardRoot } from "reka-ui"

const { openDelay = 500, closeDelay = 200 } = defineProps<{
  /** Milliseconds of hovering before it opens */
  openDelay?: number
  /** Milliseconds after leaving before it closes */
  closeDelay?: number
}>()
const open = defineModel<boolean>("open", { default: false })
</script>

<template>
  <HoverCardRoot v-model:open="open" :open-delay="openDelay" :close-delay="closeDelay">
    <slot />
  </HoverCardRoot>
</template>
