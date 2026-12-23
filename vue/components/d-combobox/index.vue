<script setup lang="ts" generic="V extends string | number | (string | number)[]">
// Like d-select, with a search field in the panel for long lists; `multiple` keeps it open and picks several. On
// reka-ui's Combobox, which filters items by their text. Pass `options`, or put items in the default slot and render
// the trigger text through #value:
//   <d-combobox v-model="country" :options="countries" placeholder="Country" />
//   <d-combobox v-model="members" multiple placeholder="Add members">
//     <template #value="{ value }">{{ value.length }} members</template>
//     <d-combobox-group>
//       <d-combobox-label>Team</d-combobox-label>
//       <d-combobox-item v-for="user in users" :key="user.id" :value="user.id">{{ user.name }}</d-combobox-item>
//     </d-combobox-group>
//   </d-combobox>
// Bring your own trigger through #trigger (it then isn't wrapped, so it can sit in a d-button-group), anchor the panel
// elsewhere with `anchor`, and put d-combobox-action in #footer for commands the search never hides:
//   <d-combobox v-model="project" :options="projects" :anchor="segment" align="start">
//     <template #trigger><d-button variant="ghost" aria-label="Switch project">...</d-button></template>
//     <template #footer><d-combobox-action @select="create">New project</d-combobox-action></template>
//   </d-combobox>

import {
  ComboboxAnchor,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxPortal,
  ComboboxRoot,
  ComboboxTrigger,
  ComboboxViewport,
} from "reka-ui"
import { computed, inject, useAttrs } from "vue"
import type { RouteLocationRaw } from "vue-router"

import DComboboxInput from "#/components/d-combobox/input.vue"
import DComboboxItem from "#/components/d-combobox/item.vue"
import { buttonStyles } from "#/utils/button-styles"
import { fieldKey } from "#/utils/field"
import DChevronUpDown from "#icons/chevron-up-down"
import DIconSearch from "#icons/search"

defineOptions({ inheritAttrs: false })

const {
  modelValue,
  options = [],
  multiple = false,
  placeholder = "Select…",
  searchPlaceholder = "Search…",
  emptyText = "No results",
  size = "md",
  disabled = false,
  required = false,
  name,
  anchor,
  align = "center",
  originX,
  contentClass,
} = defineProps<{
  /** One value, or a list with `multiple` */
  modelValue?: V
  /** Options with `to` are links: picking one also navigates */
  options?: { value: V extends (infer T)[] ? T : V; label: string; to?: RouteLocationRaw; disabled?: boolean }[]
  multiple?: boolean
  placeholder?: string
  searchPlaceholder?: string
  emptyText?: string
  size?: "md" | "sm"
  disabled?: boolean
  required?: boolean
  /** Submits the value with a surrounding form */
  name?: string
  /** Positions the panel against this element instead of the trigger, e.g. a whole breadcrumb segment */
  anchor?: HTMLElement | null
  align?: "start" | "center" | "end"
  /** With `anchor`: where the panel grows from, in px from its left edge, e.g. the center of the trigger */
  originX?: number
  /** Size the portal independently of a compact trigger. */
  contentClass?: string
}>()

// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: V]; highlight: [value: string | number | undefined] }>()
const open = defineModel<boolean>("open", { default: false })
defineSlots<{
  default?: () => unknown
  leading?: () => unknown
  value?: (props: { value: V }) => unknown
  trigger?: () => unknown
  footer?: () => unknown
}>()

const field = inject(fieldKey, undefined)
const attrs = useAttrs()

const selected = computed(() => {
  const values = modelValue === undefined ? [] : Array.isArray(modelValue) ? modelValue : [modelValue]
  return values.map((value) => options.find((option) => option.value === value)?.label ?? String(value))
})
</script>

<template>
  <ComboboxRoot
    @highlight="emit('highlight', Array.isArray($event?.value) ? undefined : $event?.value)"
    :model-value="modelValue"
    @update:model-value="emit('update:modelValue', $event as V)"
    v-model:open="open"
    :multiple="multiple"
    :disabled="disabled"
    :required="required"
    :name="name"
    :as-child="!!$slots.trigger"
    :reset-search-term-on-blur="false"
    :reset-search-term-on-select="false"
  >
    <ComboboxAnchor as-child :reference="anchor ?? undefined">
      <!-- Focusable, and named by the trigger itself rather than reka-ui's "Show popup" -->
      <ComboboxTrigger v-if="$slots.trigger" as-child v-bind="{ tabindex: 0, 'aria-label': undefined, ...$attrs }">
        <slot name="trigger" />
      </ComboboxTrigger>
      <!-- reka-ui's trigger is an unlabelled, unfocusable helper by default; here it's the field's control -->
      <ComboboxTrigger
        v-else
        :id="field?.id"
        :aria-label="attrs['aria-label'] as string | undefined"
        :aria-describedby="field?.describedBy"
        :aria-invalid="field?.invalid || undefined"
        v-bind="{ tabindex: 0, ...$attrs }"
        class="group/button relative isolate flex w-full min-w-0 items-center text-left text-sm text-neutral-strong outline-none select-none rounded-lg disabled:pointer-events-none disabled:opacity-40 not-aria-invalid:focus-visible:[--material-edge:var(--ring-color-focus)] not-aria-invalid:focus-visible:[--material-halo-color:var(--ring-color-focus-subtle)] not-aria-invalid:focus-visible:[--material-halo-width:2px] aria-invalid:[--material-edge:var(--ring-color-danger)] aria-invalid:[--material-halo-color:var(--ring-color-danger-subtle)] aria-invalid:[--material-halo-width:2px]"
        :class="size === 'md' ? 'h-8 gap-2 px-2.5' : 'h-7 gap-1.5 px-2'"
      >
        <span aria-hidden="true" :class="[buttonStyles.surface, buttonStyles.outline]" />
        <span v-if="$slots.leading" class="flex shrink-0 items-center justify-center text-neutral-weak [&>svg]:size-4">
          <slot name="leading" />
        </span>
        <span class="min-w-0 flex-1 truncate" :class="!selected.length && 'text-neutral-weak'">
          <slot v-if="selected.length && modelValue !== undefined" name="value" :value="modelValue">{{
            selected.join(", ")
          }}</slot>
          <template v-else>{{ placeholder }}</template>
        </span>
        <d-chevron-up-down class="size-4 shrink-0 text-neutral-weak" />
      </ComboboxTrigger>
    </ComboboxAnchor>
    <ComboboxPortal>
      <ComboboxContent
        position="popper"
        :align="align"
        :side-offset="6"
        :collision-padding="8"
        :style="originX === undefined ? undefined : { '--origin-x': `${originX}px` }"
        :class="[
          contentClass,
          originX === undefined
            ? 'origin-(--reka-combobox-content-transform-origin)'
            : 'origin-[var(--origin-x)_top] data-[side=top]:origin-[var(--origin-x)_bottom]',
        ]"
        class="z-50 flex max-h-[min(20rem,var(--reka-combobox-content-available-height))] w-[max(12rem,var(--reka-combobox-trigger-width))] flex-col overflow-hidden text-sm text-neutral-strong outline-none rounded-xl material-lg motion-safe:data-[state=closed]:animate-pop-out motion-safe:data-[state=open]:animate-pop-in"
      >
        <div class="shrink-0 border-b border-neutral-subtle p-1">
          <div class="flex h-7 items-center gap-2 pl-2">
            <d-icon-search class="size-4 shrink-0 text-neutral-weak" />
            <d-combobox-input :placeholder="searchPlaceholder" />
          </div>
        </div>
        <ComboboxViewport v-bind="{ tabindex: -1 }" class="min-h-0 flex-1 p-1 scroll-py-1 outline-none">
          <ComboboxEmpty class="px-2.5 py-4 text-center text-neutral-subtle">{{ emptyText }}</ComboboxEmpty>
          <slot>
            <d-combobox-item
              v-for="option in options"
              :key="option.value"
              :value="option.value"
              :text-value="option.label"
              :to="option.to"
              :disabled="option.disabled"
            >
              {{ option.label }}
            </d-combobox-item>
          </slot>
        </ComboboxViewport>
        <div v-if="$slots.footer" class="shrink-0 border-t border-neutral-subtle p-1">
          <slot name="footer" />
        </div>
      </ComboboxContent>
    </ComboboxPortal>
  </ComboboxRoot>
</template>
