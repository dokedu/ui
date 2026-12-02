// Attributes any element or component passes through to its root. Templates are type-checked against each
// component's props, and reka-ui parts only list their own, so without this `aria-label` on a d-switch or `id` on a
// reka-ui part would be an error. Ships with the layer, so apps need no setup.
declare module "vue" {
  interface HTMLAttributes {
    [attribute: `data-${string}`]: string | number | boolean | undefined
  }

  interface AllowedComponentProps {
    id?: string
    role?: string
    [attribute: `aria-${string}`]: string | number | boolean | undefined
    [attribute: `data-${string}`]: string | number | boolean | undefined
  }
}

export {}
