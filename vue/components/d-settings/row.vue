<script setup lang="ts">
// One setting in a d-settings-group: its title and description, the control at the end. The row is the control's
// field (like d-field): the title labels it, the description and `error` describe it, and an error marks it invalid.
// `control-layout="responsive"` drops wide controls (inputs, selects) under the text when the row gets narrow.
// The default slot sits under the row, e.g. a d-list that belongs to the setting. #leading sits before the title, for
// what the setting is about: a d-tone-icon, a provider logo or a d-avatar, each at size lg.
//   <d-settings-row title="Name" control-layout="responsive" :error="nameError">
//     <template #control><d-input v-model="name" /></template>
//   </d-settings-row>

import { Label } from "reka-ui"
import { computed, provide, useId, defineComponent } from "vue"

import { fieldKey } from "#/utils/field"

const {
  title,
  description,
  error,
  controlLayout = "inline",
} = defineProps<{
  title: string
  description?: string
  /** Passing a message marks the control invalid */
  error?: string
  controlLayout?: "inline" | "responsive"
}>()
const slots = defineSlots<{
  default?: () => unknown
  leading?: () => unknown
  description?: () => unknown
  control?: () => unknown
}>()

const id = useId()
const labelId = `${id}-label`
const descriptionId = `${id}-description`
const errorId = `${id}-error`

const field = computed(() => ({
  id,
  labelId,
  describedBy:
    [(description || slots.description) && descriptionId, error && errorId].filter(Boolean).join(" ") || undefined,
  invalid: Boolean(error),
}))

// Only the control is the row's field; inputs in the default slot (a list of their own) keep their own ids
const FieldScope = defineComponent((_, { slots: scoped }) => {
  provide(fieldKey, field)
  return () => scoped.default?.()
})
</script>

<template>
  <div data-slot="settings-row" class="@container/settings-row flex min-w-0 flex-col">
    <div
      class="flex min-w-0 items-center gap-3 px-4 py-3"
      :class="controlLayout === 'responsive' && '@max-sm/settings-row:flex-col @max-sm/settings-row:items-stretch'"
    >
      <!-- The leading part stays beside the text when a responsive control drops below. Its box is 40px, the lg size
           of d-tone-icon and d-avatar and about the height of title plus description, so titles line up across rows -->
      <div class="flex min-w-0 flex-1 items-center gap-3">
        <div v-if="slots.leading" class="flex size-10 shrink-0 items-center justify-center text-neutral-subtle">
          <slot name="leading" />
        </div>
        <div class="flex min-w-0 flex-1 flex-col gap-0.5 text-sm">
          <Label :id="labelId" :for="id" class="text-neutral-strong">{{ title }}</Label>
          <div v-if="description || slots.description" :id="descriptionId" class="text-pretty text-neutral-subtle">
            <slot name="description">{{ description }}</slot>
          </div>
          <p v-if="error" :id="errorId" class="text-pretty text-danger">{{ error }}</p>
        </div>
      </div>
      <div
        v-if="slots.control"
        class="flex shrink-0 items-center justify-end gap-2"
        :class="controlLayout === 'responsive' && 'w-64 @max-sm/settings-row:w-full @max-sm/settings-row:*:w-full'"
      >
        <FieldScope><slot name="control" /></FieldScope>
      </div>
    </div>
    <slot />
  </div>
</template>
