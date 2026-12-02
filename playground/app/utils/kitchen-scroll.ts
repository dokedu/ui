// The kitchen scrolls its main area, never the window, so the router can't save or reset the position itself. The
// shell records where each history entry was scrolled to; router.options.ts resets and restores it.
export const kitchenViewport = shallowRef<HTMLElement>()
export const kitchenScrollPositions = new Map<number, number>()

export function historyPosition(): number | undefined {
  const position: unknown = window.history.state?.position
  return typeof position === "number" ? position : undefined
}
