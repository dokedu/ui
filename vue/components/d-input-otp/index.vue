<script setup lang="ts">
// One box per character for short codes (sign-in, verification); pasting fills every box. v-model is the joined string.

import { PinInputInput, PinInputRoot } from "reka-ui"
import { computed, inject } from "vue"

import { fieldKey } from "#/utils/field"

const {
  length = 6,
  type = "number",
  otp = true,
  mask = false,
  placeholder,
  size = "md",
  disabled = false,
} = defineProps<{
  length?: number
  /** "number" accepts digits only and opens the numeric keyboard on phones */
  type?: "number" | "text"
  /** Lets phones offer one-time codes from messages */
  otp?: boolean
  /** Hides the characters like a password */
  mask?: boolean
  placeholder?: string
  size?: "md" | "sm"
  disabled?: boolean
}>()
const model = defineModel<string>({ default: "" })
const emit = defineEmits<{ complete: [value: string] }>()

const field = inject(fieldKey, undefined)

// reka-ui keeps one entry per box (numbers in number mode); join() turns empty entries into ""
const chars = computed({
  get: () => model.value.split("").slice(0, length),
  set: (value: string[]) => {
    model.value = value.join("").slice(0, length)
  },
})
</script>

<template>
  <PinInputRoot
    v-model="chars"
    :type="type"
    :otp="otp"
    :mask="mask"
    :placeholder="placeholder"
    :disabled="disabled"
    class="inline-flex"
    :class="size === 'md' ? 'gap-2' : 'gap-1.5'"
    @complete="emit('complete', $event.join(''))"
  >
    <PinInputInput
      v-for="index in length"
      :key="index"
      :index="index - 1"
      :id="index === 1 ? field?.id : undefined"
      :aria-describedby="field?.describedBy"
      :aria-invalid="field?.invalid || undefined"
      class="min-w-0 text-center text-sm text-neutral-strong tabular-nums outline-none rounded-lg material-default placeholder:text-neutral-weak not-disabled:hover:[--material-edge:var(--shadow-ring-strong-color)] disabled:cursor-not-allowed disabled:opacity-40 not-aria-invalid:focus:[--material-edge:var(--ring-color-focus)] not-aria-invalid:focus:[--material-halo-color:var(--ring-color-focus-subtle)] not-aria-invalid:focus:[--material-halo-width:2px] aria-invalid:[--material-edge:var(--ring-color-danger)] aria-invalid:[--material-halo-color:var(--ring-color-danger-subtle)] aria-invalid:[--material-halo-width:2px]"
      :class="size === 'md' ? 'size-8' : 'size-7'"
    />
  </PinInputRoot>
</template>
