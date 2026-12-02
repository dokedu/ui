import type { InjectionKey } from "vue"

// Set by d-radio-group, so cards join into one framed list
export const radioGroupKey: InjectionKey<{
  readonly variant: "default" | "joined"
  readonly orientation: "vertical" | "horizontal"
}> = Symbol("d-radio-group")
