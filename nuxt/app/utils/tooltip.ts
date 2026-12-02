import type { InjectionKey } from "vue"

// Set by d-tooltip-group: its tooltips use the group's provider instead of bringing their own, so they share its delay
export const tooltipGroupKey: InjectionKey<boolean> = Symbol("tooltip-group")
