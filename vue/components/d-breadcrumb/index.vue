<script setup lang="ts">
// Where the page sits in the hierarchy. Items that don't fit fold into a "…" menu; the first (root) and the
// current/last item stay, and they truncate if even that isn't enough. `max-visible` caps the count for very long
// trails: `:max-visible="2"` shows the root and the page, with `:keep-root="false"` the last two.
//   <d-breadcrumb>
//     <d-breadcrumb-item to="/workspace">Workspace</d-breadcrumb-item>
//     <d-breadcrumb-separator />
//     <d-breadcrumb-item current>Members</d-breadcrumb-item>
//   </d-breadcrumb>
// Every child gets its <li> from here rather than from the item, so an item inside a trigger is the trigger's own
// element. The nav fills its container, and that width decides what folds. Mark `current` on a direct child: the
// count is worked out from the children before anything is measured.

import { useMutationObserver, useResizeObserver } from "@vueuse/core"
import {
  Comment,
  Fragment,
  Text,
  ref,
  watch,
  shallowRef,
  shallowReactive,
  provide,
  onMounted,
  toRef,
  useTemplateRef,
} from "vue"
import type { VNode, VNodeChild } from "vue"

import Separator from "#/components/d-breadcrumb/separator.vue"
import DButton from "#/components/d-button/index.vue"
import DDropdownContent from "#/components/d-dropdown/content.vue"
import DDropdown from "#/components/d-dropdown/index.vue"
import DDropdownItem from "#/components/d-dropdown/item.vue"
import DDropdownTrigger from "#/components/d-dropdown/trigger.vue"
import { type BreadcrumbEntry, breadcrumbKey } from "#/utils/breadcrumb"
import DIconMoreHorizontal from "#icons/more-horizontal"

const {
  label = "Breadcrumb",
  size = "md",
  maxVisible,
  keepRoot = true,
} = defineProps<{
  label?: string
  size?: "md" | "sm"
  /** Shows at most this many items, the "…" not counted; more fold when even these don't fit */
  maxVisible?: number
  /** The first item stays visible; false folds it too, from the left */
  keepRoot?: boolean
}>()

const slots = defineSlots<{ default?: () => VNode[] }>()

const entries = shallowReactive(new Set<BreadcrumbEntry>())
provide(breadcrumbKey, {
  size: toRef(() => size),
  register: (entry) => {
    entries.add(entry)
    return () => entries.delete(entry)
  },
})

function flatten(nodes: VNode[]): VNode[] {
  return nodes.flatMap((node) => {
    if (node.type === Fragment) return flatten(node.children as VNode[])
    if (node.type === Comment) return []
    if (node.type === Text && !String(node.children).trim()) return []
    return [node]
  })
}

// Items folded because they don't fit, by child index; set after measuring
const fitted = shallowRef(new Set<number>())

// Called once per render, so the slot runs once. Folding by count needs no measuring, so the server renders it.
function layout(nodes: VNode[] = []) {
  const children = flatten(nodes).map((node, index) => ({
    node,
    index,
    key: node.key == null ? index : `key:${String(node.key)}`,
    separator: node.type === Separator,
  }))
  const items = children.filter((child) => !child.separator).map((child) => child.index)
  const first = items[0] ?? -1
  const last = items.at(-1) ?? -1
  const isCurrent = (index: number) => {
    const current = children[index]!.node.props?.current
    return current !== undefined && current !== false
  }
  // Fold order: left to right, never the last or current item, nor the root while it's kept
  const foldable = items.filter((index) => index !== last && !(keepRoot && index === first) && !isCurrent(index))
  const order = new Map(foldable.map((index, position) => [index, position]))
  const counted = maxVisible === undefined ? 0 : Math.min(foldable.length, Math.max(0, items.length - maxVisible))

  const isFolded = (index: number): boolean =>
    children[index]!.separator
      ? index > 0 && isFolded(index - 1)
      : order.get(index)! < counted || fitted.value.has(index)
  const anyFolded = counted > 0 || fitted.value.size > 0

  // The "…" goes after the root and its separator, or in front when the root folds too
  const separator = children.find((child) => child.separator)?.node
  const ellipsisAfter = !keepRoot ? -1 : children[first + 1]?.separator ? first + 1 : first
  type Row =
    | { kind: "child"; key: PropertyKey; index: number; node: VNode; separator: boolean; fold?: number }
    | { kind: "ellipsis" | "ellipsis-separator"; key: string }
  const ellipsis: Row[] = [
    { kind: "ellipsis", key: "ellipsis" },
    ...(separator ? [{ kind: "ellipsis-separator", key: "ellipsis-separator" } as const] : []),
  ]
  const rows: Row[] = []
  for (const child of children) {
    if (child.index === 0 && ellipsisAfter === -1) rows.push(...ellipsis)
    rows.push({ kind: "child", ...child, fold: order.get(child.index) })
    if (child.index === ellipsisAfter) rows.push(...ellipsis)
  }
  return { rows, first, last, counted, isFolded, anyFolded, separator }
}

const nav = useTemplateRef("nav")
const list = useTemplateRef("list")
const hidden = shallowRef<BreadcrumbEntry[]>([])
// Until the first measurement the trail clips instead of spilling out, so a long one is cut off for a moment at
// worst, without moving the layout
const measured = ref(false)

// Measures every child at its natural width in one synchronous pass (no paint in between), then folds items in
// fold order until the trail fits. Folded children are display:none, not unmounted, so they can be measured again.
function measure() {
  if (!nav.value || !list.value) return
  const lis = [...list.value.children] as HTMLElement[]
  list.value.style.width = "max-content"
  for (const li of lis) li.style.display = "flex"
  const widths = lis.map((li) => li.getBoundingClientRect().width)
  for (const li of lis) li.style.display = ""
  list.value.style.width = ""
  const gap = Number.parseFloat(getComputedStyle(list.value).columnGap) || 0

  const children = lis.flatMap((li, i) =>
    li.dataset.index === undefined ? [] : [{ li, index: Number(li.dataset.index), width: widths[i]! }],
  )
  const ellipsis = lis.reduce((sum, li, i) => (li.dataset.ellipsis === undefined ? sum : sum + widths[i]! + gap), 0)
  // Each foldable item goes with the separator after it. An item that turns out current (nested in a wrapper) stays.
  const foldable = children
    .filter(({ li }) => li.dataset.fold !== undefined && !li.querySelector("[data-current]"))
    .toSorted((a, b) => Number(a.li.dataset.fold) - Number(b.li.dataset.fold))
    .map((item) => {
      const next = children[children.indexOf(item) + 1]
      return next?.li.dataset.separator === undefined ? [item] : [item, next]
    })
  const counted = foldable.filter(([item]) => item!.li.dataset.counted !== undefined).length

  let total = children.reduce((sum, { width }) => sum + width + gap, -gap)
  const fold = (group: (typeof foldable)[number]) => group.reduce((sum, { width }) => sum + width + gap, 0)
  for (const group of foldable.slice(0, counted)) total -= fold(group)
  if (counted) total += ellipsis
  let folded = counted
  const available = nav.value.clientWidth + 0.5
  while (folded < foldable.length && total > available) {
    total -= foldable[folded]!.reduce((sum, { width }) => sum + width + gap, 0)
    if (folded === 0) total += ellipsis
    folded++
  }

  const next = foldable.slice(counted, folded).map(([item]) => item!.index)
  if (next.length !== fitted.value.size || next.some((index) => !fitted.value.has(index))) {
    fitted.value = new Set(next)
  }
  const nextHidden = foldable
    .slice(0, folded)
    .toSorted(([a], [b]) => a!.index - b!.index)
    .flatMap(([item]) =>
      [...entries].filter((entry) => entry.el.value instanceof Node && item!.li.contains(entry.el.value)),
    )
  if (nextHidden.length !== hidden.value.length || nextHidden.some((entry, i) => entry !== hidden.value[i])) {
    hidden.value = nextHidden
  }
}

// On mount, before the first paint; then whenever the room or the content changes. Neither observer sees what folding
// changes (the nav's size, class attributes), so measuring can't loop.
onMounted(() => {
  measure()
  measured.value = true
  document.fonts?.ready.then(measure)
})
useResizeObserver(nav, measure)
useMutationObserver(list, measure, { childList: true, subtree: true, characterData: true })
watch([() => maxVisible, () => keepRoot], measure, { flush: "post" })

// Renders an item's slot inside the menu
const SlotContent = (props: { content?: () => unknown }) => props.content?.() as VNodeChild
</script>

<template>
  <nav ref="nav" :aria-label="label" class="w-full min-w-0">
    <ol ref="list" class="flex min-w-0 items-center gap-0.5 text-sm" :class="!measured && 'overflow-hidden'">
      <template v-for="trail in [layout(slots.default?.())]" :key="0">
        <template v-for="row in trail.rows" :key="row.key">
          <template v-if="row.kind === 'child'">
            <li
              v-if="row.separator"
              role="presentation"
              aria-hidden="true"
              :data-index="row.index"
              data-separator
              class="shrink-0 items-center"
              :class="trail.isFolded(row.index) ? 'hidden' : 'flex'"
            >
              <component :is="row.node" />
            </li>
            <!-- The first and last item shrink and truncate once nothing is left to fold; the others fold instead -->
            <li
              v-else
              :data-index="row.index"
              :data-fold="row.fold"
              :data-counted="(row.fold !== undefined && row.fold < trail.counted) || undefined"
              class="items-center"
              :class="[
                row.index === trail.first || row.index === trail.last ? 'min-w-0' : 'shrink-0',
                trail.isFolded(row.index) ? 'hidden' : 'flex',
              ]"
            >
              <component :is="row.node" />
            </li>
          </template>
          <li
            v-else-if="row.kind === 'ellipsis'"
            data-ellipsis
            class="shrink-0 items-center"
            :class="trail.anyFolded ? 'flex' : 'hidden'"
          >
            <d-dropdown>
              <d-dropdown-trigger>
                <d-button variant="ghost" :size="size" aria-label="Show hidden breadcrumbs">
                  <template #leading><d-icon-more-horizontal /></template>
                </d-button>
              </d-dropdown-trigger>
              <d-dropdown-content>
                <d-dropdown-item v-for="entry in hidden" :key="entry.id" :to="entry.to">
                  <template v-if="entry.slots.leading" #leading>
                    <slot-content :content="entry.slots.leading" />
                  </template>
                  <slot-content :content="entry.slots.default" />
                </d-dropdown-item>
              </d-dropdown-content>
            </d-dropdown>
          </li>
          <li
            v-else
            role="presentation"
            aria-hidden="true"
            data-ellipsis
            class="shrink-0 items-center"
            :class="trail.anyFolded ? 'flex' : 'hidden'"
          >
            <component :is="trail.separator" />
          </li>
        </template>
      </template>
    </ol>
  </nav>
</template>
