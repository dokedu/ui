// Routes remain the source of truth, so new component pages appear automatically.
const categories: Record<string, string[]> = {
  Foundations: ["colors", "typography", "shadows", "icons"],
  Actions: ["button", "button-group", "link", "toggle", "segmented", "hover"],
  Forms: [
    "input",
    "textarea",
    "number-field",
    "input-otp",
    "tags-input",
    "select",
    "combobox",
    "checkbox",
    "radio-group",
    "switch",
    "slider",
  ],
  "Date and time": [
    "date-picker",
    "date-range-picker",
    "date-time-picker",
    "date-field",
    "date-range-field",
    "time-field",
    "calendar",
    "range-calendar",
  ],
  Navigation: ["breadcrumb", "tabs", "pagination"],
  Overlays: [
    "alert-dialog",
    "command",
    "context-menu",
    "dialog",
    "drawer",
    "dropdown",
    "hover-card",
    "popover",
    "tooltip",
  ],
  Feedback: ["toast", "banner", "progress", "loader", "skeleton", "empty-state"],
  Display: [
    "avatar",
    "badge",
    "tone-icon",
    "kbd",
    "card",
    "list",
    "table",
    "accordion",
    "collapsible",
    "separator",
    "scroll-area",
  ],
  Layout: ["app-shell", "content-shell", "sidebar", "settings"],
}

const titles: Record<string, string> = { colors: "Colors & themes", "input-otp": "Input OTP" }

export function useKitchen() {
  const router = useRouter()
  const pages = computed(() =>
    router
      .getRoutes()
      // Full-screen layouts render without the kitchen, so they aren't pages of their own
      .filter((route) => route.path !== "/" && !route.meta.bare)
      .map((route) => {
        const slug = route.path.slice(1)
        return {
          path: route.path,
          title: titles[slug] ?? slug.replaceAll("-", " ").replace(/^./, (letter) => letter.toUpperCase()),
          group: Object.entries(categories).find(([, slugs]) => slugs.includes(slug))?.[0] ?? "Components",
        }
      })
      .sort((a, b) => a.title.localeCompare(b.title)),
  )
  const groups = computed(() =>
    [...Object.keys(categories), "Components"]
      .map((title) => ({
        title,
        pages: pages.value
          .filter((page) => page.group === title)
          .sort((a, b) =>
            title === "Foundations" || title === "Layout"
              ? categories[title]!.indexOf(a.path.slice(1)) - categories[title]!.indexOf(b.path.slice(1))
              : a.title.localeCompare(b.title),
          ),
      }))
      .filter((group) => group.pages.length),
  )
  return { pages, groups }
}
