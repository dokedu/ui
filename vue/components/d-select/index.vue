<script setup lang="ts" generic="T extends string | number">
// Picks one value from a short, known list, on reka-ui's Select (keyboard, typeahead, form value). Pass `options` for
// a plain list, or put items in the default slot for groups, labels and custom content:
//   <d-select v-model="role" :options="[{ value: 'admin', label: 'Admin' }, { value: 'member', label: 'Member' }]" />
//   <d-select v-model="team" placeholder="Choose a team">
//     <d-select-group>
//       <d-select-label>Product</d-select-label>
//       <d-select-item value="design">Design</d-select-item>
//       <d-select-item value="research" disabled>Research</d-select-item>
//     </d-select-group>
//     <d-select-separator />
//     <d-select-item value="none">No team</d-select-item>
//   </d-select>

import { SelectContent, SelectPortal, SelectRoot, SelectTrigger, SelectValue, SelectViewport } from "reka-ui"
import { inject } from "vue"

import DSelectItem from "#/components/d-select/item.vue"
import { buttonStyles } from "#/utils/button-styles"
import { fieldKey } from "#/utils/field"
import DChevronUpDown from "#icons/chevron-up-down"

defineOptions({ inheritAttrs: false })

const {
  modelValue,
  options = [],
  placeholder = "Select…",
  size = "md",
  disabled = false,
  required = false,
  name,
} = defineProps<{
  modelValue?: T
  options?: { value: T; label: string; disabled?: boolean }[]
  placeholder?: string
  size?: "md" | "sm"
  disabled?: boolean
  required?: boolean
  /** Submits the value with a surrounding form */
  name?: string
}>()

// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: T] }>()
const open = defineModel<boolean>("open", { default: false })

let wasOpen = false
function onPointerDown(event: PointerEvent) {
  if (event.pointerType !== "mouse" || event.button !== 0 || event.ctrlKey) return
  wasOpen = open.value
  event.preventDefault()
}
function onClick(event: MouseEvent) {
  if (event.detail === 0) return
  if (!wasOpen) open.value = true
  wasOpen = false
}
defineSlots<{ default?: () => unknown; leading?: () => unknown }>()

const field = inject(fieldKey, undefined)
</script>

<template>
  <SelectRoot
    :model-value="modelValue"
    @update:model-value="emit('update:modelValue', $event as T)"
    v-model:open="open"
    :disabled="disabled"
    :required="required"
    :name="name"
  >
    <SelectTrigger
      :id="field?.id"
      :aria-describedby="field?.describedBy"
      :aria-invalid="field?.invalid || undefined"
      v-bind="{ onPointerdownCapture: onPointerDown, onClick, ...$attrs }"
      class="group group/button relative isolate flex w-full min-w-0 items-center text-left text-sm text-neutral-strong outline-none select-none rounded-lg disabled:pointer-events-none disabled:opacity-40 not-aria-invalid:focus-visible:[--material-edge:var(--ring-color-focus)] not-aria-invalid:focus-visible:[--material-halo-color:var(--ring-color-focus-subtle)] not-aria-invalid:focus-visible:[--material-halo-width:2px] aria-invalid:[--material-edge:var(--ring-color-danger)] aria-invalid:[--material-halo-color:var(--ring-color-danger-subtle)] aria-invalid:[--material-halo-width:2px]"
      :class="size === 'md' ? 'h-8 gap-2 px-2.5' : 'h-7 gap-1.5 px-2'"
    >
      <!-- A native label also puts its control in :hover. Only paint hover when the pointer is over the trigger itself. -->
      <span
        aria-hidden="true"
        :class="buttonStyles.surface"
        class="group-enabled/button:pointer-events-auto material-default hover:bg-surface-hover group-active/button:bg-surface-pressed"
      />
      <span
        v-if="$slots.leading"
        class="pointer-events-none flex shrink-0 items-center justify-center text-neutral-weak [&>svg]:size-4"
      >
        <slot name="leading" />
      </span>
      <SelectValue
        :placeholder="placeholder"
        class="min-w-0 flex-1 truncate group-data-placeholder:text-neutral-weak"
      />
      <d-chevron-up-down class="pointer-events-none size-4 shrink-0 text-neutral-weak" />
    </SelectTrigger>
    <SelectPortal>
      <SelectContent
        position="popper"
        align="center"
        :side-offset="6"
        :collision-padding="8"
        class="z-50 flex max-h-[min(20rem,var(--reka-select-content-available-height))] min-w-[max(12rem,var(--reka-select-trigger-width))] origin-(--reka-select-content-transform-origin) flex-col overflow-hidden text-sm text-neutral-strong outline-none rounded-xl material-lg motion-safe:data-[state=closed]:animate-pop-out motion-safe:data-[state=open]:animate-pop-in"
      >
        <SelectViewport class="scroll-py-1 p-1">
          <slot>
            <d-select-item
              v-for="option in options"
              :key="option.value"
              :value="option.value"
              :disabled="option.disabled"
            >
              {{ option.label }}
            </d-select-item>
          </slot>
        </SelectViewport>
      </SelectContent>
    </SelectPortal>
  </SelectRoot>
</template>
