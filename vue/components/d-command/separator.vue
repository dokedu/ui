<script setup lang="ts">
// A line between groups of d-command; it hides while searching

import { inject } from "vue"

import { commandKey } from "#/utils/command"

const command = inject(commandKey)!
</script>

<template>
  <div v-show="!command.search.value.trim()" role="separator" class="-mx-1 my-1 h-px bg-tint-strong" />
</template>
