<script setup lang="ts">
// Takes the height between header and footer and scrolls on its own. The overlay scrollbar takes no space, so the
// links keep their width whether the list overflows or not.

import DScrollArea from "#/components/d-scroll-area/index.vue"
</script>

<template>
  <d-scroll-area class="flex-1" viewport-class="overscroll-y-none">
    <div class="flex flex-col"><slot /></div>
  </d-scroll-area>
</template>
