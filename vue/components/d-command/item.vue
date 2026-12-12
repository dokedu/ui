<script setup lang="ts">
// A row in d-command, found by its text, `value` and `keywords`. Picking it (click or Enter) closes the palette.

import { ListboxItem } from "reka-ui"
import { ref, computed, watchEffect, inject, onMounted, onUpdated, onBeforeUnmount, useTemplateRef, useId } from "vue"
import type { RouteLocationRaw } from "vue-router"

import DMenuItem from "#/components/d-menu/item.vue"
import { commandKey, commandGroupKey, commandMatch } from "#/utils/command"

const {
  value,
  keywords = [],
  tone = "neutral",
  disabled = false,
  to,
} = defineProps<{
  /** Searched instead of the text when set */
  value?: string
  /** More words that find the item, e.g. synonyms or its group */
  keywords?: string[]
  tone?: "neutral" | "danger" | "success" | "warning" | "info" | "purple"
  disabled?: boolean
  /** Makes the item a link */
  to?: RouteLocationRaw
}>()

const emit = defineEmits<{ select: [event: Event] }>()
defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()

const command = inject(commandKey)!
const group = inject(commandGroupKey, undefined)
const id = Symbol()
const fallbackValue = useId()

const label = useTemplateRef("label")
const text = ref("")
const readText = () => (text.value = label.value?.textContent?.trim() ?? "")
onMounted(readText)
onUpdated(readText)

const visible = computed(() => commandMatch(command.search.value, value ?? text.value, keywords))
watchEffect(() => {
  command.matches.set(id, visible.value)
  group?.set(id, visible.value)
})
onBeforeUnmount(() => {
  command.matches.delete(id)
  group?.delete(id)
})

function select(event: Event) {
  if (!visible.value || disabled) return event.preventDefault()
  emit("select", event)
  if (!event.defaultPrevented) command.close()
}
</script>

<template>
  <ListboxItem
    v-show="visible"
    as-child
    :value="value ?? fallbackValue"
    :disabled="disabled || !visible"
    @select="select"
  >
    <d-menu-item :tone="tone" :to="to">
      <template v-if="$slots.leading" #leading><slot name="leading" /></template>
      <span ref="label"><slot /></span>
      <template v-if="$slots.trailing" #trailing><slot name="trailing" /></template>
    </d-menu-item>
  </ListboxItem>
</template>
