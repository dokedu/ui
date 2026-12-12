<script setup lang="ts">
import { Label } from "reka-ui"
import { computed, provide, useId } from "vue"

import { fieldKey } from "#/utils/field"

// Label, description and error around one control (d-input, d-select, ...), connected through fieldKey
const { label, description, error } = defineProps<{
  label?: string
  description?: string
  /** Passing a message marks the field invalid */
  error?: string
}>()

const id = useId()
const descriptionId = `${id}-description`
const errorId = `${id}-error`
const labelId = `${id}-label`

provide(
  fieldKey,
  computed(() => ({
    id,
    labelId: label ? labelId : undefined,
    describedBy: [description && descriptionId, error && errorId].filter(Boolean).join(" ") || undefined,
    invalid: Boolean(error),
  })),
)
</script>

<template>
  <div class="flex w-full min-w-0 flex-col gap-1.5">
    <div v-if="label || description" class="flex flex-col gap-0.5">
      <Label
        v-if="label"
        :id="labelId"
        :for="id"
        class="flex w-full items-center gap-2 leading-5 select-none"
        :class="error ? 'text-danger' : 'text-neutral-strong'"
      >
        <span class="min-w-0 flex-1 truncate">{{ label }}</span>
      </Label>
      <p v-if="description" :id="descriptionId" class="text-xs leading-4 text-neutral-subtle">{{ description }}</p>
    </div>
    <slot />
    <p v-if="error" :id="errorId" class="text-xs leading-4 text-danger">{{ error }}</p>
  </div>
</template>
