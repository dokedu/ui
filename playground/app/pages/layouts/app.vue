<script setup lang="ts">
definePageMeta({ bare: true })
useHead({ title: "App · Dokedu UI" })
// ?variant=flat opens the flat app shell
const route = useRoute()
const variant = computed(() => (route.query.variant === "flat" ? "flat" : "inset"))
</script>

<template>
  <div class="h-dvh">
    <k-layout initial="inbox" standalone :variant="variant" />
    <d-toast-viewport />
  </div>
</template>
