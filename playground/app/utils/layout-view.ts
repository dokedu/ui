// The views of the app shell examples. They switch in place, so an example never leaves the page it's on.
export type LayoutSettingsPage =
  | "settings"
  | "settings-members"
  | "settings-billing"
  | "settings-profile"
  | "settings-notifications"
export type LayoutView =
  | "inbox"
  | "notifications"
  | "design"
  | "engineering"
  | "operations"
  | "members"
  | LayoutSettingsPage

export const layoutTeams: Partial<Record<LayoutView, string>> = {
  design: "Design",
  engineering: "Engineering",
  operations: "Operations",
}

export function isLayoutSettings(view: LayoutView): view is LayoutSettingsPage {
  return view.startsWith("settings")
}
