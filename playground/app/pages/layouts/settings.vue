<script setup lang="ts">
definePageMeta({ bare: true })
useHead({ title: "Settings · Dokedu UI" })
</script>

<template>
  <div class="h-dvh">
    <k-layout initial="settings" standalone />
    <d-toast-viewport />
  </div>
</template>
