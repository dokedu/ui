import type { ComputedRef, InjectionKey } from "vue"

// Shared by d-field and the control inside it, so label, description and error connect without wiring
export type FieldContext = ComputedRef<{
  id: string
  /** For controls a <label for> can't name (radio groups, sliders): point aria-labelledby here */
  labelId: string | undefined
  describedBy: string | undefined
  invalid: boolean
}>

export const fieldKey: InjectionKey<FieldContext> = Symbol("d-field")
