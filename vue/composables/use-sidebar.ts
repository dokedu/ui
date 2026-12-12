import { inject } from "vue"

// Reads and toggles the sidebar of the surrounding d-app-shell, e.g. for a menu item that hides it
import { sidebarKey } from "#/utils/sidebar"

export function useSidebar() {
  const sidebar = inject(sidebarKey, undefined)
  if (!sidebar) throw new Error("useSidebar() needs a surrounding <d-app-shell>")
  return sidebar
}
