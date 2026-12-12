<script setup lang="ts">
// The "Time" row under d-date-time-picker's calendar. It gives the time field its own label context, so the field
// doesn't take the id and description of a d-field around the picker:
//   <d-date-time-picker-time-row><d-time-field size="sm" … /></d-date-time-picker-time-row>

import { Label } from "reka-ui"
import { computed, provide, useId } from "vue"

import { fieldKey } from "#/utils/field"

const id = useId()
const labelId = `${id}-label`

provide(
  fieldKey,
  computed(() => ({ id, labelId, describedBy: undefined, invalid: false })),
)
</script>

<template>
  <div class="mt-3 flex items-center justify-between gap-3 border-t border-neutral-subtle pt-3">
    <Label :id="labelId" :for="id" class="text-neutral-subtle select-none">Time</Label>
    <div class="w-36"><slot /></div>
  </div>
</template>
