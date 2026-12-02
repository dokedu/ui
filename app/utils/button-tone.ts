import type { ComputedRef, InjectionKey } from "vue"

export type ButtonTone = "neutral" | "danger" | "success" | "warning" | "info" | "purple"
export type ButtonVariant = "solid" | "outline" | "soft" | "ghost" | "link"

// A surface like d-banner provides defaults, so buttons inside match it unless they set their own
export const buttonDefaultsKey: InjectionKey<ComputedRef<{ tone?: ButtonTone; variant?: ButtonVariant }>> =
  Symbol("button-defaults")
