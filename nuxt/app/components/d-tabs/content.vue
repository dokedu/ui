<script setup lang="ts">
import { TabsContent } from "reka-ui"

const { value } = defineProps<{ value: string }>()
</script>

<template>
  <TabsContent
    :value="value"
    class="rounded-lg outline-none focus-visible:outline-2 focus-visible:outline-solid focus-visible:outline-offset-2 focus-visible:outline-(--ring-color-focus)"
  >
    <slot />
  </TabsContent>
</template>
