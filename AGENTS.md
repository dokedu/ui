# Dokedu UI

The shared UI kit for Dokedu apps (Dokedu, Atlasflow, Klarbook, Momentso, ...): design tokens and generic `d-*`
components, shipped as Vue components and a Nuxt layer.

- Only generic building blocks belong here (`d-button`, `d-input`, `d-dropdown`, `d-dialog`, ...). Nothing tied to one
  product (mail, billing, admin); that stays in the app.
- A component joins the kit once two apps need it.

## Stack

- Nuxt 4 (latest stable). Must also work in apps on the Nuxt 5 nightly, so use only APIs both have.
- Vue 3.5, Tailwind CSS 4, reka-ui 2, VueUse
- TypeScript 7.1 (`.vue` files are checked through `@vue/content-mapper`), oxlint, oxfmt
- pnpm, mise

## Commands

Run everything as a mise task:

- `mise run dev`: the kitchen (`playground/`), one page per component
- `mise run fmt`, `mise run lint`, `mise run typecheck`

## How apps use it

```sh
pnpm add @dokedu/ui
```

```ts
// nuxt.config.ts
export default defineNuxtConfig({ extends: ["@dokedu/ui/nuxt"] })
```

- One package, one entry per platform. The Nuxt layer lives in `nuxt/` and is exported as `@dokedu/ui/nuxt`; there is
  no root entry. A new platform (`@dokedu/ui/react`, ...) gets its own folder and export next to it.

- The layer adds Tailwind's Vite plugin, VueUse core auto-imports and `@nuxt/fonts`.
- `@dokedu/ui/vue` exports the same components by name. Add each one to `vue/index.ts`. Import dependencies
  explicitly in `vue/`, using `#/` for local imports. Keep Nuxt APIs in `nuxt/`.
- The module (`nuxt/modules/dokedu-ui.ts`) generates `.nuxt/dokedu-ui.css`: the kit's tokens plus `@source` lines for
  every layer's `app/` folder, and adds it to `css`. An app with its own `@theme` or `@apply` sets
  `dokeduUi: { css: false }` and starts its Tailwind entry with `@import "#dokedu-ui-css";`.
- Toasts: mount `<d-toast-viewport />` once in the app's `app.vue`, then call `useToast().toast({ title })`.
- An app's own `d-*` component with the same name replaces the kit's. Use that only as a stopgap and fix the kit.
- Every version is a GitHub Release (`gh release create v2.1.0`, with short notes), which publishes it to npm. Versions
  start at 2.0.0 (0.x and 1.x on npm belong to an old, deprecated package) and follow semver: breaking changes bump the
  major (2 → 3) and come with a note in `CHANGELOG.md` on how to migrate, new features the minor, fixes the patch.

## Tokens

- Colors: `vue/assets/css/radix-colors.css` (Radix scales), mapped to semantic tokens in
  `vue/assets/css/main.css`.
- Tailwind's own palette is switched off: there is no `bg-red-500`. Use the semantic utilities:
  - surfaces: `bg-layer-0` (page), `bg-layer-1`, `bg-layer-2` (raised), `bg-layer-3` (selected inside a track); `bg-tint-subtle`, `bg-tint`,
    `bg-tint-strong` for hover and pressed
  - text: `text-neutral-strong`, `text-neutral`, `text-neutral-subtle`, `text-neutral-weak`
  - borders and rings: `border-neutral-subtle`, `border-neutral`, `ring-neutral-strong`, ...
  - tones: `accent`, `danger`, `success`, `warn`, `attention`, `info`, `purple`, each with `bg-*-subtle`,
    `bg-*`, `bg-*-strong`, `text-*`, `text-on-*`, `border-*`, `ring-*`
- Focus styles use `ring-focus` (rings, input edges) and `ring-focus-subtle` (input halos) only, never a neutral ring.
- Raised surfaces use the `material-*` utilities (`material-default` for controls and cards, `material-lg` for menus,
  popovers, tooltips and toasts, `material-xl` for dialogs and drawers; `material-border` is edge only). A material
  is fill, edge and shadow only; set the radius with `rounded-*` next to it. Their edge is a ring shadow, tuned
  through `--material-edge`, `--material-halo-color` and `--material-halo-width`.
- Never write raw colors (hex, `oklch()`, `--radix-*`) or arbitrary color values in components. Add a token instead.
- Dark mode: every token resolves through `light-dark()`. `data-theme="light|dark"` on any element forces a scheme for
  that subtree; `useTheme()` sets it on `<html>`. No `dark:` utilities.
- Floating panels animate with `motion-safe:data-[state=open]:animate-pop-in` and
  `motion-safe:data-[state=closed]:animate-pop-out`, from reka-ui's `--reka-*-transform-origin`.

## Components

- One folder per component in `vue/components/`: `d-dropdown/index.vue` is `<d-dropdown>`, `d-dropdown/item.vue` is
  `<d-dropdown-item>`.
- Build on reka-ui wherever it has a primitive (dialog, dropdown, select, combobox, tooltip, popover, tabs, ...).
  Import from `"reka-ui"` explicitly; the kit doesn't register reka-ui components globally.
- Compound components mirror reka-ui's parts (`d-dropdown`, `d-dropdown-trigger`, `d-dropdown-content`, ...).
  Triggers use `as-child`, so the app passes its own `d-button`.
- Use VueUse for anything it covers (`useEventListener`, `useElementSize`, `useTimeoutFn`, `useClipboard`,
  `useColorMode`, ...) instead of writing it by hand.
- Props are destructured with defaults in `defineProps`. `v-model` goes through `defineModel` when it has a default
  (`boolean`, `string` text, lists). Value pickers that can start empty (select, combobox, radio group, tabs,
  accordion, segmented, number field) declare `modelValue` and a typed `update:modelValue` emit instead: an optional
  `defineModel<T>()` emits `T | undefined`, so `v-model="ref('member')"` wouldn't type-check in apps.
- Templates are type-checked against each component's props, including attributes that fall through. reka-ui parts
  only list their own props. `vue/types/attributes.d.ts` allows `id`, `role`, `aria-*` and `data-*` everywhere (it
  ships with the layer, so apps need no setup). Other native attributes go in as an object (`v-bind="{ alt }"`), and
  so do `data-*` attributes on components, which would otherwise be read as camelCase props. Elements
  that need native attributes typed (`@click` on `d-button`) get plain roots (`v-if` NuxtLink / `v-else` button),
  not a dynamic `<component :is>` or `Primitive`.
- Shared props stay consistent across components: `size` (`lg | md | sm`), `tone`
  (`neutral | danger | success | warning | info | purple`), `variant`, `disabled`.
- Cursors: default everywhere; only external links get the pointer (a base rule in `main.css`). No `cursor-pointer`.
- Text is `text-sm` unless there's a reason. Controls are `h-8` (md) or `h-7` (sm); `rounded-lg`.
- Page actions (Save, Create, Invite, Request, ...) go in d-content-shell's `#actions`, next to the breadcrumb. Never put
  buttons beside a title in the body: d-settings-header and d-settings-section take none. An action that belongs to one
  setting is that row's `#control`.
- Comments say why, not what. Each component starts with one or two lines on what it's for, plus a short usage
  example for compound components.
- Icons come from [`@dokedu/icons`](https://github.com/dokedu/icons); the kit extends its Nuxt layer
  (`@dokedu/icons/nuxt`), so apps get them through the kit: one component per icon, used as `<d-icon-name>` and sized with `size-*` (`size-4` is the
  native 16px). They're listed on the kitchen's icons page.
  - The kit draws no icons of its own (lint-enforced). Add or change an icon in `dokedu/icons`, publish a release there
    (it goes to npm), then bump `@dokedu/icons` here.
  - Names are Lucide-style, object first, then modifiers: `file-plus`, `arrow-up-right`, `user-settings`, `eye-off`.
    Some concepts keep our own name: `close` (x), `settings` (cog), `search`, `more-horizontal`, `success`, `error`.
- Chevrons and menu carets are `d-chevron-*` (`up`, `down`, `left`, `right`, `up-down`, `first`, `last`) and
  `d-caret-*` (`up`, `down`, `left`, `right`) from the same package. Never a `d-icon-chevron-*`.
- Form controls read `fieldKey` (`vue/utils/field.ts`) so `d-field` connects its label, description and error.

## Kitchen

- Every component has a page in `playground/app/pages/<component>.vue`, built from `k-page` and `k-section`, showing
  every variant, size and state. The navigation lists pages on its own.
- Every page starts with one main example: a `k-section` without a title, showing the component's common form, then titled sections for sizes, variants and states.
- Keep the copy minimal: one short line under the page title, sections are a title and the example, no explanation paragraphs. The examples explain themselves.
- If it isn't in the kitchen, it isn't in the kit. Internal building blocks (`d-pill`, `d-menu-item`) show on the pages of the components that use them, and close variants show on their base component's page (`d-secret-input` on Input).

## Code

- All file and folder names are lowercase.
- Specs and docs are short bullet points.
- Keep copy and examples neutral: "workspace", "team", "organization". No semicolons in visible copy. Use a period or a comma.

## Commits

- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org): `type(scope): summary`.
- Types: `feat`, `fix`, `refactor`, `perf`, `style`, `docs`, `test`, `build`, `ci`, `chore`, `revert`.
- The scope is the component or area, without the `d-` prefix: `feat(dropdown): add checkbox items`,
  `fix(tokens): raise danger text contrast`, `docs(kitchen): add select states`.
- Summary in the imperative, lowercase, no period, under 72 characters. A body only when the why isn't obvious.
- Breaking changes get a `!` (`feat(dialog)!: rename size prop`) and a migration note in `CHANGELOG.md`.
- One logical change per commit.
