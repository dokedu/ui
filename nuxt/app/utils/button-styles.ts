// d-button's box and ghost look, in one place so controls that must look like a ghost button (d-breadcrumb-item)
// can't drift from it
type Size = "md" | "sm" | "inline"

// Every literal class is written out so Tailwind finds it
const heights = { md: "h-8 rounded-lg", sm: "h-7 rounded-lg", inline: "h-6 rounded-md" } as const
// The slot box already has room around a 16px icon, so the gap shrinks to keep icon and text ~6px apart
const gaps = { md: "gap-0", sm: "gap-0.5", inline: "gap-1" } as const
const paddingStart = {
  normal: { md: "pl-2", sm: "pl-1.5", inline: "pl-1" },
  narrow: { md: "pl-1", sm: "pl-0.5", inline: "pl-0.5" },
} as const
const paddingEnd = {
  normal: { md: "pr-2", sm: "pr-1.5", inline: "pr-1" },
  narrow: { md: "pr-1", sm: "pr-0.5", inline: "pr-0.5" },
} as const

export const buttonStyles = {
  // Its own group name, so a button inside a d-hover row (group/hover) doesn't light up with the row
  base: "group/button relative isolate inline-flex items-center justify-center text-sm text-nowrap outline-none select-none focus-visible:outline-2 focus-visible:outline-solid focus-visible:outline-offset-2 focus-visible:outline-(--ring-color-focus)",
  /**
   * The box of a button with a label. A side with a slot gets 4px of padding, the same as above and below the slot
   * box, so an avatar sits evenly; `narrow` keeps the height with less room on the other sides.
   */
  box: (size: Size, { narrow = false, leading = false, trailing = false } = {}) => [
    heights[size],
    gaps[size],
    leading ? "pl-1" : paddingStart[narrow ? "narrow" : "normal"][size],
    trailing ? "pr-1" : paddingEnd[narrow ? "narrow" : "normal"][size],
  ],
  // Icon-only buttons are square; give them an aria-label
  iconSizes: {
    md: "size-8 shrink-0 rounded-lg",
    sm: "size-7 shrink-0 rounded-lg",
    inline: "size-6 shrink-0 rounded-md",
  },
  // `narrow` icon-only: about two thirds of the height wide
  narrowIconSizes: {
    md: "h-8 w-6 shrink-0 rounded-lg",
    sm: "h-7 w-5 shrink-0 rounded-lg",
    inline: "h-6 w-4.5 shrink-0 rounded-md",
  },
  /**
   * The background as its own layer, like d-hover's: color changes (hover, open) are instant, and pressing insets it
   * by 1px with an ease-out. Reduced motion skips the press. Inherits the radius, so d-button-group's squared
   * corners apply to it too. Render it as the first child: `<span aria-hidden="true" :class="[surface, fill]" />`
   */
  surface:
    "pointer-events-none absolute inset-0 -z-10 rounded-[inherit] transition-[inset] duration-100 ease-out motion-safe:group-active/button:inset-px motion-reduce:transition-none",
  // Fills for the surface. Outline is shared with the field-like triggers (d-select, d-combobox)
  outline:
    "material-default [--outline-hover:linear-gradient(var(--background-color-tint-subtle),var(--background-color-tint-subtle))] group-hover/button:bg-(image:--outline-hover) group-active/button:[--outline-hover:linear-gradient(var(--background-color-tint),var(--background-color-tint))]",
  // Ghost is split from its text, so a ghost box can keep the fill with text of its own
  ghost: {
    neutral:
      "group-hover/button:bg-tint group-active/button:bg-tint-strong group-data-[state=open]/button:bg-tint group-data-[state=on]/button:bg-tint-strong group-data-[state=active]/button:bg-tint-strong",
    danger:
      "group-hover/button:bg-danger-subtle-hover group-active/button:bg-danger-subtle-active group-data-[state=open]/button:bg-danger-subtle-hover",
    success:
      "group-hover/button:bg-success-subtle-hover group-active/button:bg-success-subtle-active group-data-[state=open]/button:bg-success-subtle-hover",
    warning:
      "group-hover/button:bg-warn-subtle-hover group-active/button:bg-warn-subtle-active group-data-[state=open]/button:bg-warn-subtle-hover",
    info: "group-hover/button:bg-info-subtle-hover group-active/button:bg-info-subtle-active group-data-[state=open]/button:bg-info-subtle-hover",
    purple:
      "group-hover/button:bg-purple-subtle-hover group-active/button:bg-purple-subtle-active group-data-[state=open]/button:bg-purple-subtle-hover",
  },
  ghostText: {
    neutral:
      "text-neutral-subtle hover:text-neutral-strong data-[state=open]:text-neutral-strong data-[state=on]:text-neutral-strong data-[state=active]:text-neutral-strong",
    danger: "text-danger",
    success: "text-success",
    warning: "text-warn",
    info: "text-info",
    purple: "text-purple-strong",
  },
  /**
   * The leading and trailing slots: a square box the button's height minus 4px a side. Icons stay 16px and centered;
   * avatars fill it; wider content like keycaps widens it
   */
  slot: {
    md: "flex h-6 min-w-6 shrink-0 items-center justify-center has-[>:not(svg):not([data-avatar])]:px-1 p-0.5 [&>svg]:size-4 [&>[data-avatar]]:size-5 [&>[data-avatar]]:text-[0.625rem]",
    sm: "flex h-5 min-w-5 shrink-0 items-center justify-center has-[>:not(svg):not([data-avatar])]:px-1 p-0.5 [&>svg]:size-4 [&>[data-avatar]]:size-4 [&>[data-avatar]]:text-[0.5625rem]",
    inline:
      "flex h-4 min-w-4 shrink-0 items-center justify-center has-[>:not(svg):not([data-avatar])]:px-1 [&>svg]:size-4 [&>[data-avatar]]:size-4 [&>[data-avatar]]:text-[0.5rem]",
  },
  /** Slots of a link-variant button, which sits in running text and has no box of its own */
  icon: "flex shrink-0 items-center [&>svg]:size-4",
  /** The label: a little extra room so text doesn't hug the icons */
  label: "px-0.5",
} as const
