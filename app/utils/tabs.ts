import type { InjectionKey } from "vue"

// Set by d-tabs-list, so each trigger picks the line or pill look
export const tabsListKey: InjectionKey<{ readonly variant: "line" | "pill" | "plain"; readonly size: "md" | "sm" }> =
  Symbol("d-tabs-list")
