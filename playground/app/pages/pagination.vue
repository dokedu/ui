<script setup lang="ts">
const page = ref(4)
const smallPage = ref(4)
const short = ref(1)
</script>

<template>
  <k-page title="Pagination" description="Page numbers with previous and next.">
    <k-section>
      <d-pagination v-model:page="page" :total="240" />
    </k-section>

    <k-section title="Few pages">
      <d-pagination v-model:page="short" :total="30" />
    </k-section>

    <k-section title="Small">
      <d-pagination v-model:page="smallPage" :total="240" size="sm" :sibling-count="0" />
    </k-section>

    <k-section title="Disabled">
      <d-pagination :page="3" :total="100" disabled />
    </k-section>
  </k-page>
</template>
