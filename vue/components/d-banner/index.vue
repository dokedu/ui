<script setup lang="ts">
// An inline message about the page or section it sits in. Danger and warning are announced right away; the rest
// politely. Put an icon in #leading to show one. With `dismissible`, the close button sets v-model:open to false.

import { computed, provide } from "vue"

import DButton from "#/components/d-button/index.vue"
import { buttonDefaultsKey } from "#/utils/button-tone"
import DIconClose from "#icons/close"

type Tone = "neutral" | "danger" | "success" | "warning" | "info" | "purple"

const {
  tone = "neutral",
  title,
  description,
  dismissible = false,
} = defineProps<{
  tone?: Tone
  title?: string
  description?: string
  dismissible?: boolean
}>()

provide(
  buttonDefaultsKey,
  computed(() => ({ tone, variant: "outline" as const })),
)
const open = defineModel<boolean>("open", { default: true })
const emit = defineEmits<{ dismiss: [] }>()
const slots = defineSlots<{ default?: () => unknown; leading?: () => unknown; actions?: () => unknown }>()

const tones = {
  neutral: { surface: "bg-tint-subtle-solid text-neutral-strong", muted: "text-neutral-subtle" },
  danger: { surface: "bg-danger-subtle text-danger", muted: "" },
  success: { surface: "bg-success-subtle text-success", muted: "" },
  warning: { surface: "bg-warn-subtle text-warn", muted: "" },
  info: { surface: "bg-info-subtle text-info", muted: "" },
  purple: { surface: "bg-purple-subtle text-purple-strong", muted: "" },
} as const satisfies Record<Tone, { surface: string; muted: string }>

const urgent = computed(() => tone === "danger" || tone === "warning")

function dismiss() {
  open.value = false
  emit("dismiss")
}
</script>

<template>
  <div
    v-if="open"
    :role="urgent ? 'alert' : 'status'"
    class="flex w-full items-start gap-2.5 rounded-xl px-3 py-2.5 text-sm"
    :class="tones[tone].surface"
  >
    <span v-if="slots.leading" class="flex h-5 shrink-0 items-center [&>svg]:size-4"><slot name="leading" /></span>
    <div class="flex min-w-0 flex-1 flex-col gap-0.5 py-px">
      <p v-if="title" class="font-medium">{{ title }}</p>
      <div v-if="slots.default || description" :class="tones[tone].muted">
        <slot>{{ description }}</slot>
      </div>
    </div>
    <div v-if="slots.actions || dismissible" class="-my-1 -mr-1 flex shrink-0 items-center gap-1">
      <div v-if="slots.actions" class="flex items-center gap-2"><slot name="actions" /></div>
      <d-button v-if="dismissible" variant="ghost" size="sm" aria-label="Dismiss" @click="dismiss">
        <template #leading><d-icon-close /></template>
      </d-button>
    </div>
  </div>
</template>
