import type { InjectionKey, Ref } from "vue"

// Shared by d-app-shell and the parts that react to the sidebar: its trigger, d-sidebar-header and d-content-shell
export interface SidebarContext {
  /** The desktop sidebar is showing */
  open: Ref<boolean>
  /** The mobile drawer is showing */
  mobileOpen: Ref<boolean>
  /** Below the md breakpoint, where the sidebar is a drawer; false until mounted */
  mobile: Readonly<Ref<boolean>>
  /** False while the sidebar can't hide; its trigger is gone above md */
  collapsible: Readonly<Ref<boolean>>
  /** `inset` raises the content as a panel beside the sidebar; `flat` puts both on one plane with a line between */
  variant: Readonly<Ref<"inset" | "flat">>
  /** Toggles the drawer on mobile and the sidebar elsewhere */
  toggle: () => void
}

export const sidebarKey: InjectionKey<SidebarContext> = Symbol("d-app-shell")
