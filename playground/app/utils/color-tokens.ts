// Literal utilities keep Tailwind's theme variables alive for the dynamic swatch previews.
export type ColorToken = {
  utility: string
  name: string
  description: string
  kind: "bg" | "text" | "border" | "ring"
}

type ColorGroup = { id: string; title: string; description: string; tokens: ColorToken[] }
const namespaces: Record<string, string> = {
  bg: "background",
  text: "text",
  border: "border",
  divide: "divide",
  ring: "ring",
}

function token(utility: string, description: string): ColorToken {
  const [prefix, ...role] = utility.split("-")
  return {
    utility,
    description,
    name: `--${namespaces[prefix!]}-color-${role.join("-")}`,
    kind: prefix === "divide" ? "border" : (prefix as ColorToken["kind"]),
  }
}

function tone(id: string, title: string, description: string, utilities: string): ColorGroup {
  const uses = [
    `Quiet background for ${description.toLowerCase()}`,
    "Hover fill for subtle controls and rows.",
    "Pressed or selected fill for subtle controls and rows.",
    "Solid fill for prominent actions and status indicators.",
    "Hover or emphasized state of the solid fill.",
    "Colored text and icons on neutral or subtle surfaces.",
    "High-contrast headings and labels on subtle surfaces.",
    "Text and icons on the matching solid fill.",
    "Default edge for tinted controls and status panels.",
    "Emphasized edge for interactive or selected controls.",
    "Quiet ring around tinted controls.",
    "Interaction ring for tinted controls.",
    "Strong focus or selected-state ring.",
  ]
  return { id, title, description, tokens: utilities.split(" ").map((utility, index) => token(utility, uses[index]!)) }
}

export const colorGroups: ColorGroup[] = [
  {
    id: "layers",
    title: "Layers",
    description: "Three background layers establish the page, content, and raised surfaces.",
    tokens: [
      token("bg-layer-0", "Page shell, app chrome, and recessed areas."),
      token("bg-layer-1", "Main content surfaces and panels."),
      token("bg-layer-2", "Raised controls, menus, popovers, and dialogs."),
      token("bg-layer-3", "The selected item inside a track, like an active pill tab."),
    ],
  },
  {
    id: "tints",
    title: "Tints",
    description: "Transparent interaction overlays and their opaque counterparts.",
    tokens: [
      token("bg-surface-hover", "Hover fill derived from the current surface."),
      token("bg-surface-pressed", "Pressed fill derived from the current surface."),
      token("bg-tint-subtle", "Quiet hover overlay on any background layer."),
      token("bg-tint", "Hover, active, or selected overlay."),
      token("bg-tint-strong", "Pressed or emphasized overlay."),
      token("bg-tint-subtle-solid", "Opaque resting fill for soft neutral controls."),
      token("bg-tint-solid", "Opaque hover fill for soft neutral controls."),
      token("bg-tint-strong-solid", "Opaque pressed fill for soft neutral controls."),
      token("bg-tint-inverse-subtle", "Quiet hover overlay on inverted surfaces like primary."),
      token("bg-tint-inverse", "Hover overlay on inverted surfaces, e.g. a primary button."),
      token("bg-tint-inverse-strong", "Pressed overlay on inverted surfaces."),
    ],
  },
  {
    id: "text",
    title: "Text",
    description: "Four semantic roles for text hierarchy. Body and strong text currently share the same scale step.",
    tokens: [
      token("text-neutral-strong", "Headings and primary labels."),
      token("text-neutral", "Default body copy."),
      token("text-neutral-subtle", "Supporting text and descriptions."),
      token("text-neutral-weak", "Placeholders and de-emphasized metadata."),
    ],
  },
  {
    id: "borders",
    title: "Borders",
    description: "Resting edges and separators. Divide utilities apply edges between siblings.",
    tokens: [
      token("border-neutral-subtle", "Hairline separators and quiet surface edges."),
      token("border-neutral", "Default borders for inputs and panels."),
      token("border-neutral-strong", "Emphasized component borders."),
      token("divide-neutral-subtle", "Hairline dividers between list rows."),
      token("divide-neutral", "Stronger dividers between adjacent sections."),
    ],
  },
  {
    id: "rings",
    title: "Rings",
    description: "Rings sit one scale step above borders to signal interaction.",
    tokens: [
      token("ring-neutral-subtle", "Quiet ring around a control or swatch."),
      token("ring-neutral", "Default interactive edge."),
      token("ring-neutral-strong", "Emphasized interaction, such as a selected card."),
      token("ring-focus", "Keyboard focus ring and the edge of a focused input."),
      token("ring-focus-subtle", "Halo around a focused input."),
      {
        utility: "ring-offset-layer-1",
        name: "--ring-offset-color-layer-1",
        description: "Focus-ring gap matching the content surface.",
        kind: "bg",
      },
    ],
  },
  {
    id: "neutral-fills",
    title: "Neutral fills",
    description: "Opaque neutral fills between tints and primary. Keep hover and pressed overlays on tint tokens.",
    tokens: [
      token("bg-neutral-subtle", "Low-emphasis neutral indicators and fills."),
      token("bg-neutral", "Default neutral indicators and fills."),
      token("bg-neutral-strong", "Emphasized neutral indicators and fills."),
    ],
  },
  {
    id: "primary",
    title: "Primary",
    description: "Brand-neutral solid fills for the most prominent actions.",
    tokens: [
      token("bg-primary", "Primary solid buttons and high-emphasis accents."),
      token("text-on-primary", "Text and icons on primary fills."),
    ],
  },
  tone(
    "accent",
    "Accent",
    "Selected states and primary color accents.",
    "bg-accent-subtle bg-accent-subtle-hover bg-accent-subtle-active bg-accent bg-accent-strong text-accent text-accent-strong text-on-accent border-accent border-accent-strong ring-accent-subtle ring-accent ring-accent-strong",
  ),
  tone(
    "danger",
    "Danger",
    "Destructive actions and error states.",
    "bg-danger-subtle bg-danger-subtle-hover bg-danger-subtle-active bg-danger bg-danger-strong text-danger text-danger-strong text-on-danger border-danger border-danger-strong ring-danger-subtle ring-danger ring-danger-strong",
  ),
  {
    id: "muted-status",
    title: "Muted status text",
    description: "Quieter status labels within otherwise neutral rows.",
    tokens: [
      token("text-danger-muted", "Failure labels that should not overpower the row."),
      token("text-warn-muted", "Caution labels alongside secondary text."),
    ],
  },
  tone(
    "warn",
    "Warning",
    "Caution states and non-blocking alerts.",
    "bg-warn-subtle bg-warn-subtle-hover bg-warn-subtle-active bg-warn bg-warn-strong text-warn text-warn-strong text-on-warn border-warn border-warn-strong ring-warn-subtle ring-warn ring-warn-strong",
  ),
  tone(
    "success",
    "Success",
    "Positive states and confirmations.",
    "bg-success-subtle bg-success-subtle-hover bg-success-subtle-active bg-success bg-success-strong text-success text-success-strong text-on-success border-success border-success-strong ring-success-subtle ring-success ring-success-strong",
  ),
  tone(
    "attention",
    "Attention",
    "Items needing attention and important notices.",
    "bg-attention-subtle bg-attention-subtle-hover bg-attention-subtle-active bg-attention bg-attention-strong text-attention text-attention-strong text-on-attention border-attention border-attention-strong ring-attention-subtle ring-attention ring-attention-strong",
  ),
  tone(
    "info",
    "Info",
    "Informational states and contextual messages.",
    "bg-info-subtle bg-info-subtle-hover bg-info-subtle-active bg-info bg-info-strong text-info text-info-strong text-on-info border-info border-info-strong ring-info-subtle ring-info ring-info-strong",
  ),
  tone(
    "purple",
    "Purple",
    "Secondary accents and categorical labels.",
    "bg-purple-subtle bg-purple-subtle-hover bg-purple-subtle-active bg-purple bg-purple-strong text-purple text-purple-strong text-on-purple border-purple border-purple-strong ring-purple-subtle ring-purple ring-purple-strong",
  ),
  {
    id: "overlay",
    title: "Overlay",
    description: "Scrims separate modal content from the interface behind it.",
    tokens: [token("bg-overlay", "Backdrop behind dialogs and drawers in either theme.")],
  },
]
