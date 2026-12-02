import type { InjectionKey, Ref, Slots } from "vue"
import type { RouteLocationRaw } from "vue-router"

// Shared by d-breadcrumb and its items: the size, and what the "…" menu needs to show an item that doesn't fit
export interface BreadcrumbEntry {
  id: string
  el: Readonly<Ref<unknown>>
  readonly to: RouteLocationRaw | undefined
  slots: Slots
}

export interface BreadcrumbContext {
  size: Readonly<Ref<"md" | "sm">>
  /** Returns the function that removes the entry again */
  register: (entry: BreadcrumbEntry) => () => void
}

export const breadcrumbKey: InjectionKey<BreadcrumbContext> = Symbol("d-breadcrumb")
