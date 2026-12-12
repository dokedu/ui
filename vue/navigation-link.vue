<script setup lang="ts">
import { getCurrentInstance, inject } from "vue"
import type { RouteLocationRaw } from "vue-router"

import { linkKey } from "#/platform"

defineOptions({ inheritAttrs: false })
const { to, activeClass, exactActiveClass } = defineProps<{
  to: RouteLocationRaw
  activeClass?: string
  exactActiveClass?: string
}>()
const link = inject(linkKey, undefined)
const routerLink = getCurrentInstance()!.appContext.app.component("RouterLink")
</script>

<template>
  <component
    :is="link ?? routerLink"
    v-if="link || (routerLink && !(typeof to === 'string' && /^(?:[a-z][\w+.-]*:|\/\/)/i.test(to)))"
    :to="to"
    :active-class="activeClass"
    :exact-active-class="exactActiveClass"
    v-bind="$attrs"
    ><slot
  /></component>
  <a v-else :href="typeof to === 'string' ? to : to.path" v-bind="$attrs"><slot /></a>
</template>
