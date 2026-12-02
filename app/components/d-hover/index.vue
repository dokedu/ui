<script setup lang="ts">
// A hover surface for custom rows and tiles that aren't a d-button: hover and focus appear instantly,
// while pressing and releasing gently inset the surface.
//   <d-hover full-width :active="selected">
//     <NuxtLink to="/members" class="flex w-full items-center gap-2 px-2 py-1.5">Members</NuxtLink>
//   </d-hover>
// Put the focusable element inside; the surface follows its keyboard focus.
const {
  active = false,
  hoverable = true,
  pressable = true,
  focusable = true,
  fullWidth = false,
  background = "bg-tint",
  radius = "rounded-lg",
} = defineProps<{
  /** Shows the surface without hover, e.g. for the current item */
  active?: boolean
  hoverable?: boolean
  /** Shrinks the surface while pressed */
  pressable?: boolean
  /** Shows the surface and a focus ring when the element inside has keyboard focus */
  focusable?: boolean
  fullWidth?: boolean
  /** Background utility of the surface */
  background?: string
  /** Radius utility of the surface */
  radius?: string
}>()
</script>

<template>
  <div class="group/hover relative flex items-center" :class="fullWidth ? 'w-full' : 'w-fit'">
    <div
      aria-hidden="true"
      class="pointer-events-none absolute inset-0 transition-[inset] duration-100 ease-out motion-reduce:transition-none"
      :class="[
        background,
        radius,
        active ? 'opacity-100' : 'opacity-0',
        hoverable && 'group-hover/hover:opacity-100',
        pressable && 'group-active/hover:inset-px',
        focusable &&
          'group-has-focus-visible/hover:opacity-100 group-has-focus-visible/hover:outline-2 group-has-focus-visible/hover:outline-solid group-has-focus-visible/hover:outline-offset-2 group-has-focus-visible/hover:outline-(--ring-color-focus)',
      ]"
    />
    <div class="relative flex w-full min-w-0 items-center [&_:focus-visible]:outline-none">
      <slot />
    </div>
  </div>
</template>
