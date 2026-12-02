import { isVNode } from "vue"
import type { Component, VNode } from "vue"

export type KitchenSection = { id: string; title: string }

export function sectionAnchor(title: string) {
  return title
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "")
}

// Reads the table of contents from a page's slot vnodes, so it renders on the server instead of popping in after
// hydration. Picks up k-section titles and plain <h2 id> headings.
export function collectSections(nodes: unknown, section: Component, found: KitchenSection[] = []) {
  if (!Array.isArray(nodes)) return found
  for (const node of nodes as unknown[]) {
    if (!isVNode(node)) continue
    const vnode = node as VNode
    const props = vnode.props ?? {}
    if (vnode.type === section && typeof props.title === "string") {
      found.push({ id: sectionAnchor(props.title), title: props.title })
    } else if (vnode.type === "h2" && typeof props.id === "string" && typeof vnode.children === "string") {
      found.push({ id: props.id, title: vnode.children.trim() })
    } else {
      collectSections(vnode.children, section, found)
    }
  }
  return found
}
