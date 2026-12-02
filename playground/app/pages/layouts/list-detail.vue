<script setup lang="ts">
definePageMeta({ bare: true })
useHead({ title: "List and detail · Dokedu UI" })
</script>

<template>
  <div class="h-dvh">
    <k-layout initial="members" standalone />
    <d-toast-viewport />
  </div>
</template>
