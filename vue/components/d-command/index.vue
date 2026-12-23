<script setup lang="ts">
// A command palette: a search field over a filtered list of actions and links, in a dialog near the top. `shortcut`
// toggles it from anywhere ("mod+k" is ⌘K on Apple devices and Ctrl+K elsewhere):
//   <d-command v-model:open="open" shortcut="mod+k">
//     <template #trigger><d-button>Search</d-button></template>
//     <d-command-input placeholder="Search…" />
//     <d-command-list>
//       <d-command-group heading="Workspace">
//         <d-command-item :keywords="['add']" @select="create">New workspace</d-command-item>
//         <d-command-item to="/settings">Settings</d-command-item>
//       </d-command-group>
//     </d-command-list>
//     <d-command-empty />
//   </d-command>

import { onKeyStroke } from "@vueuse/core"
import { DialogContent, DialogOverlay, DialogPortal, DialogRoot, DialogTitle, ListboxRoot, Slot } from "reka-ui"
import { ref, computed, watch, reactive, provide, useTemplateRef, useId } from "vue"

import { useDialogStack, dialogNestedKey } from "#/composables/use-dialog-stack"
import { commandKey } from "#/utils/command"

defineOptions({ inheritAttrs: false })

const {
  title = "Command palette",
  shortcut,
  dim = true,
} = defineProps<{
  /** Read by screen readers when the palette opens */
  title?: string
  /** Toggles the palette, e.g. "mod+k" or "/". Without a modifier it doesn't fire while typing in a field. */
  shortcut?: string
  /** Disable dimming while previewing changes on the page. */
  dim?: boolean
}>()
const emit = defineEmits<{ highlight: [value: string | undefined] }>()
const open = defineModel<boolean>("open", { default: false })
defineSlots<{ default?: () => unknown; trigger?: () => unknown }>()

const search = ref("")
const matches = reactive(new Map<symbol, boolean>())
const listId = useId()
provide(commandKey, { search, listId, matches, close: () => (open.value = false) })

const { nested } = useDialogStack(open)
provide(dialogNestedKey, nested)

let opener: HTMLElement | null = null
watch(
  open,
  (isOpen) => {
    if (!isOpen) return emit("highlight", undefined)
    search.value = ""
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null
  },
  { flush: "sync" },
)
function restoreFocus(event: Event) {
  event.preventDefault()
  if (opener?.isConnected) opener.focus({ preventScroll: true })
  opener = null
}

const listbox = useTemplateRef("listbox")
let highlighted: HTMLElement | null = null
onKeyStroke(
  (event) => {
    if (!shortcut) return false
    const parts = shortcut.toLowerCase().split("+")
    const key = parts.pop()
    const apple = /Mac|iPhone|iPad/.test(navigator.platform)
    const wants = {
      meta: parts.includes("meta") || (apple && parts.includes("mod")),
      ctrl: parts.includes("ctrl") || (!apple && parts.includes("mod")),
      shift: parts.includes("shift"),
      alt: parts.includes("alt"),
    }
    if (event.key.toLowerCase() !== key) return false
    if (event.metaKey !== wants.meta || event.ctrlKey !== wants.ctrl || event.altKey !== wants.alt) return false
    if (wants.shift && !event.shiftKey) return false
    const target = event.target as HTMLElement | null
    const typing = target?.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target?.tagName ?? "")
    return !(typing && !parts.length && !target?.closest("[data-command]"))
  },
  (event) => {
    if (event.isComposing || event.repeat) return
    event.preventDefault()
    open.value = !open.value
  },
)

const anyMatch = computed(() => [...matches.values()].some(Boolean))
watch(anyMatch, (any) => {
  if (!any && listbox.value) {
    listbox.value.highlightedElement = null
    emit("highlight", undefined)
  }
})
function onHighlight(item: { ref: HTMLElement; value: unknown } | undefined) {
  highlighted = item?.ref ?? null
  if (open.value) emit("highlight", typeof item?.value === "string" ? item.value : undefined)
}
function keepHighlight() {
  if (listbox.value && highlighted?.isConnected && !highlighted.hasAttribute("data-disabled"))
    listbox.value.highlightedElement = highlighted
}
function onOpenAutoFocus() {
  highlighted = null
  listbox.value?.highlightFirstItem()
}
</script>

<template>
  <DialogRoot v-model:open="open">
    <Slot
      v-if="$slots.trigger"
      aria-haspopup="dialog"
      :aria-expanded="open"
      v-bind="{ 'data-state': open ? 'open' : 'closed', onClick: () => (open = true) }"
    >
      <slot name="trigger" />
    </Slot>
    <DialogPortal>
      <DialogOverlay
        :class="dim && 'bg-overlay'"
        class="fixed inset-0 z-60 motion-safe:data-[state=closed]:animate-fade-out motion-safe:data-[state=open]:animate-fade-in"
      />
      <DialogContent
        v-bind="{ ...$attrs, 'aria-describedby': undefined, 'data-nested': nested || undefined, 'data-command': '' }"
        class="fixed top-[12dvh] left-1/2 z-60 flex max-h-[76dvh] w-[calc(100vw-2rem)] max-w-lg -translate-x-1/2 flex-col overflow-hidden text-sm text-neutral outline-none rounded-xl material-xl motion-safe:data-[state=closed]:animate-pop-out motion-safe:data-[state=open]:animate-pop-in motion-safe:transition-[scale,translate,opacity] data-nested:-translate-y-2 data-nested:scale-[0.97] data-nested:opacity-80"
        @open-auto-focus="onOpenAutoFocus"
        @close-auto-focus="restoreFocus"
      >
        <DialogTitle class="sr-only">{{ title }}</DialogTitle>
        <ListboxRoot
          ref="listbox"
          highlight-on-hover
          class="flex min-h-0 flex-1 flex-col"
          @highlight="onHighlight"
          @leave="keepHighlight"
        >
          <slot />
        </ListboxRoot>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
