<script setup lang="ts">
// Works as a reka-ui trigger: wrap it in `<XTrigger as-child>`; the open state shows through data-state.
// Two roots rather than one dynamic one, so templates type-check native attributes (@click, aria-*) against them.
// The background is a d-hover-style layer inside the root (buttonStyles.surface) rather than a d-hover around it: the
// root has to stay the button itself for reka-ui triggers (focus return) and for d-button-group's corner rules.

import { computed, inject } from "vue"
import type { RouteLocationRaw } from "vue-router"

import DLoader from "#/components/d-loader/index.vue"
import NavigationLink from "#/navigation-link.vue"
import { buttonStyles } from "#/utils/button-styles"
import { buttonDefaultsKey } from "#/utils/button-tone"

type Variant = "solid" | "outline" | "soft" | "ghost" | "link"
type Tone = "neutral" | "danger" | "success" | "warning" | "info" | "purple"
type Size = "md" | "sm" | "inline"

const {
  variant: variantProp,
  tone: toneProp,
  size = "md",
  type = "button",
  disabled = false,
  loading = false,
  spread = false,
  narrow = false,
  to,
} = defineProps<{
  variant?: Variant
  tone?: Tone
  size?: Size
  type?: "button" | "submit" | "reset"
  disabled?: boolean
  /** Shows a loader over the content, keeping the width; the button can't be used meanwhile */
  loading?: boolean
  /** Fills the width, label left-aligned and truncated; `center` keeps the label centered, e.g. for a form's submit */
  spread?: boolean | "center"
  /** Same height, less horizontal room; icon-only buttons get a slim box instead of a square */
  narrow?: boolean
  /** Renders a NavigationLink to this location instead of a button, with the same look */
  to?: RouteLocationRaw
}>()

const defaults = inject(buttonDefaultsKey, undefined)
const tone = computed<Tone>(() => toneProp ?? defaults?.value.tone ?? "neutral")
const variant = computed<Variant>(() => variantProp ?? defaults?.value.variant ?? "outline")

const slots = defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()

// Fills go on the surface layer and react to the button's hover and press through group-*/button. Solid fills keep
// their color and lay a tint over it; primary is inverted, so it takes the inverse tint.
const tones = {
  neutral: {
    text: "text-neutral-strong",
    onSolid: "text-on-primary",
    solid:
      "bg-primary group-hover/button:bg-[image:linear-gradient(var(--background-color-tint-inverse),var(--background-color-tint-inverse))] group-active/button:bg-[image:linear-gradient(var(--background-color-tint-inverse-strong),var(--background-color-tint-inverse-strong))]",
    soft: "bg-tint-subtle-solid group-hover/button:bg-tint-solid group-active/button:bg-tint-strong-solid",
  },
  danger: {
    text: "text-danger",
    onSolid: "text-on-danger",
    solid:
      "bg-danger group-hover/button:bg-[image:linear-gradient(var(--background-color-tint),var(--background-color-tint))] group-active/button:bg-[image:linear-gradient(var(--background-color-tint-strong),var(--background-color-tint-strong))]",
    soft: "bg-danger-subtle group-hover/button:bg-danger-subtle-hover group-active/button:bg-danger-subtle-active",
  },
  success: {
    text: "text-success",
    onSolid: "text-on-success",
    solid:
      "bg-success group-hover/button:bg-[image:linear-gradient(var(--background-color-tint),var(--background-color-tint))] group-active/button:bg-[image:linear-gradient(var(--background-color-tint-strong),var(--background-color-tint-strong))]",
    soft: "bg-success-subtle group-hover/button:bg-success-subtle-hover group-active/button:bg-success-subtle-active",
  },
  warning: {
    text: "text-warn",
    onSolid: "text-on-warn",
    solid:
      "bg-warn group-hover/button:bg-[image:linear-gradient(var(--background-color-tint),var(--background-color-tint))] group-active/button:bg-[image:linear-gradient(var(--background-color-tint-strong),var(--background-color-tint-strong))]",
    soft: "bg-warn-subtle group-hover/button:bg-warn-subtle-hover group-active/button:bg-warn-subtle-active",
  },
  info: {
    text: "text-info",
    onSolid: "text-on-info",
    solid:
      "bg-info group-hover/button:bg-[image:linear-gradient(var(--background-color-tint),var(--background-color-tint))] group-active/button:bg-[image:linear-gradient(var(--background-color-tint-strong),var(--background-color-tint-strong))]",
    soft: "bg-info-subtle group-hover/button:bg-info-subtle-hover group-active/button:bg-info-subtle-active",
  },
  purple: {
    text: "text-purple-strong",
    onSolid: "text-on-purple",
    solid:
      "bg-purple group-hover/button:bg-[image:linear-gradient(var(--background-color-tint),var(--background-color-tint))] group-active/button:bg-[image:linear-gradient(var(--background-color-tint-strong),var(--background-color-tint-strong))]",
    soft: "bg-purple-subtle group-hover/button:bg-purple-subtle-hover group-active/button:bg-purple-subtle-active",
  },
} as const

// The material's edge is a box-shadow outside the box, so outline needs no height compensation
const fill = computed(() => {
  const t = tones[tone.value]
  switch (variant.value) {
    case "solid":
      return t.solid
    case "outline":
      return buttonStyles.outline
    case "soft":
      return t.soft
    case "ghost":
      return buttonStyles.ghost[tone.value]
    case "link":
      return undefined
  }
})

const text = computed(() => {
  const t = tones[tone.value]
  switch (variant.value) {
    case "solid":
      return t.onSolid
    case "ghost":
      return buttonStyles.ghostText[tone.value]
    case "link":
      return [t.text, "underline-offset-4 hover:underline"]
    default:
      return t.text
  }
})

const classes = computed(() => [
  buttonStyles.base,
  // A link sits in running text, so it takes no height or padding of its own
  variant.value === "link"
    ? "gap-1 rounded-sm"
    : slots.default
      ? buttonStyles.box(size, { narrow, leading: !!slots.leading, trailing: !!slots.trailing })
      : (narrow ? buttonStyles.narrowIconSizes : buttonStyles.iconSizes)[size],
  text.value,
  spread && "w-full min-w-0",
  disabled && "pointer-events-none opacity-40",
  loading && "pointer-events-none",
])
// Hidden rather than removed while loading, so the button keeps its width
const content = computed(() => loading && "opacity-0")
// A link sits in running text, so its slots are just the icon
const slotClass = computed(() => (variant.value === "link" ? buttonStyles.icon : buttonStyles.slot[size]))
</script>

<template>
  <NavigationLink
    v-if="to !== undefined"
    :to="to"
    :aria-disabled="disabled || loading || undefined"
    :aria-busy="loading || undefined"
    v-bind="{ 'data-variant': variant }"
    :class="classes"
  >
    <span v-if="fill" aria-hidden="true" :class="[buttonStyles.surface, fill]" />
    <span v-if="slots.leading" :class="[slotClass, content]"><slot name="leading" /></span>
    <span
      v-if="slots.default"
      :class="[
        variant !== 'link' && buttonStyles.label,
        spread && (spread === 'center' ? 'min-w-0 truncate' : 'min-w-0 flex-1 truncate text-left'),
        content,
      ]"
      ><slot
    /></span>
    <span v-if="slots.trailing" :class="[slotClass, content]"><slot name="trailing" /></span>
    <span v-if="loading" class="absolute inset-0 grid place-items-center"><d-loader /></span>
  </NavigationLink>
  <button
    v-else
    :type="type"
    :disabled="disabled || loading"
    :aria-busy="loading || undefined"
    :data-variant="variant"
    :class="classes"
  >
    <span v-if="fill" aria-hidden="true" :class="[buttonStyles.surface, fill]" />
    <span v-if="slots.leading" :class="[slotClass, content]"><slot name="leading" /></span>
    <span
      v-if="slots.default"
      :class="[
        variant !== 'link' && buttonStyles.label,
        spread && (spread === 'center' ? 'min-w-0 truncate' : 'min-w-0 flex-1 truncate text-left'),
        content,
      ]"
      ><slot
    /></span>
    <span v-if="slots.trailing" :class="[slotClass, content]"><slot name="trailing" /></span>
    <span v-if="loading" class="absolute inset-0 grid place-items-center"><d-loader /></span>
  </button>
</template>
