# Changelog

## Unreleased

- Theme colors now come from a single generator. Replace raw scale variables with semantic utilities. Replace `data-theme` overrides with `useTheme()` in Nuxt or `themeStyles()` in Vue.

## 2.1.0

- Vue apps can import components by name from `@dokedu/ui/vue` and styles from `@dokedu/ui/style.css`.
- The Nuxt layer still registers VueUse core composables. If you use `@vueuse/nuxt` for other VueUse packages
  or its DevTools panel, install the module in your app.

## 2.0.1

- `d-segmented` and `d-tabs` (pill variant): the selection slides with transforms only, so it stays smooth while the
  app is busy. It animated its width too, which can't run off the main thread: a busy frame froze the slide mid-way,
  then it jumped. Same look and timing as before.
- `useSlidingIndicator` also returns `box` (the selected item's x and width), for indicators drawn in pieces.

## 2.0.0

- The kit is on npm now. The version jumps from 0.3.1 to 2.0.0 because 0.x and 1.x on npm belong to an old package
  under the same name. From here on it follows semver: breaking changes bump the major.
- Breaking: the Nuxt layer moved to its own entry. To migrate:
  - `package.json`: `"@dokedu/ui": "github:dokedu/ui#v0.3.1"` → `"@dokedu/ui": "^2.0.0"`
  - `nuxt.config.ts`: `extends: ["@dokedu/ui"]` → `extends: ["@dokedu/ui/nuxt"]`
- `@dokedu/icons` comes from npm too (`^0.3.2`), with the same icons as 0.3.1. Apps that list it themselves can switch
  to `"@dokedu/icons": "^0.3.2"`.
- No component changes.

## 0.3.1

- Removes the Playwright setup that came in with 0.3.0 (config, tests, `mise run test`). Nothing changes for apps.

## 0.3.0

- New `d-resize-handle`: drag a panel's edge (left, right, top or bottom) to resize it, or use the arrow keys.
- `d-app-shell resizable` lets the desktop sidebar be dragged wider or narrower; bind `v-model:sidebar-width` to keep
  the size. Off by default.

- Apps type-check `aria-*`, `data-*`, `id` and `role` on kit components without errors. The kit's attribute types sat in
  node_modules, which Nuxt's tsconfig excludes; the kit now registers them itself.

- `d-settings-row` takes `#leading`: an icon (in a d-tone-icon), logo or avatar before the title.

- Breaking: d-settings-header and d-settings-section drop `#actions`. Page actions go in d-content-shell's `#actions`, next
  to the breadcrumb; an action for one setting goes in its row's `#control`.

- `d-content-shell` takes `:scroll="false"`: the body becomes a plain column that fills the panel, for pages that
  scroll their own part (a list that loads more near the end, a log that sticks to the bottom).

## 0.2.0

- Breaking: the icons are our own set now, from [`@dokedu/icons`](https://github.com/dokedu/icons) (the kit extends
  its Nuxt layer, so apps need no setup; plain Vue apps can import `@dokedu/icons/vue`), drawn on a 16px grid (stroke 1.25). Every earlier icon is gone, and names follow Lucide's
  style, object first, then modifiers (`file-plus`, `eye-off`, `user-settings`). To migrate:
  - Rename each `d-icon-*` tag with the table below, and the same for imports from `#components` (`DIconGear` →
    `DIconSettings`). For any other name, find the closest icon on the kitchen's icons
    page.
  - Icons are 16px instead of 18px. Drop `size-4.5` that sized an icon to the old grid, or use `size-4`.
  - `d-chevron-*` and `d-caret-*` come from the set too, same tags. The chevrons are a bit bigger and lighter than
    before (8 wide at stroke 1.25, were 6 wide at 1.5); the carets look the same. New: `d-chevron-first`,
    `d-chevron-last`.
  - Installing needs read access to `dokedu/icons`, like `dokedu/ui`. An app's own `d-icon-*` overrides still work but
    should go.

  | Before                          | Now                                      | Used in                                                |
  | ------------------------------- | ---------------------------------------- | ------------------------------------------------------ |
  | `d-icon-alert-info`             | `d-icon-info`                            | kit, kitchen                                           |
  | `d-icon-alert-warning`          | `d-icon-warning`                         | kit, kitchen                                           |
  | `d-icon-apartment-building`     | `d-icon-building`                        | kitchen                                                |
  | `d-icon-archive`                | same                                     | kitchen, atlasflow ship                                |
  | `d-icon-arrow-door-out`         | `d-icon-logout`                          | atlasflow web, atlasflow ship                          |
  | `d-icon-arrow-down`             | same                                     | kit                                                    |
  | `d-icon-arrow-left`             | same                                     | kitchen, atlasflow web                                 |
  | `d-icon-arrow-right`            | same                                     | kitchen                                                |
  | `d-icon-arrow-rotate-clockwise` | `d-icon-refresh`                         | kitchen, atlasflow web                                 |
  | `d-icon-arrow-trend-up`         | `d-icon-trending-up`                     | atlasflow web                                          |
  | `d-icon-arrow-up`               | same                                     | kit                                                    |
  | `d-icon-arrow-up-right`         | same                                     | kitchen, vendor-ui                                     |
  | `d-icon-ban`                    | same                                     | atlasflow web                                          |
  | `d-icon-bell`                   | same                                     | kitchen                                                |
  | `d-icon-branch`                 | `d-icon-git-branch`                      | atlasflow web                                          |
  | `d-icon-calendar`               | same                                     | kit, momentso                                          |
  | `d-icon-chart-bar`              | same                                     | atlasflow web                                          |
  | `d-icon-chart-pie`              | same                                     | momentso                                               |
  | `d-icon-check`                  | same                                     | kit, kitchen, atlasflow web                            |
  | `d-icon-circle-check`           | `d-icon-success`                         | atlasflow web, momentso                                |
  | `d-icon-circle-info`            | `d-icon-info`                            | atlasflow web                                          |
  | `d-icon-circle-user`            | `d-icon-user-circle`                     | kitchen, atlasflow web, momentso                       |
  | `d-icon-circle-warning`         | `d-icon-alert-circle`                    | atlasflow web                                          |
  | `d-icon-circle-xmark`           | `d-icon-error`                           | momentso                                               |
  | `d-icon-clock`                  | same                                     | kitchen                                                |
  | `d-icon-code`                   | same                                     | atlasflow web                                          |
  | `d-icon-code-square`            | `d-icon-square-code`                     | atlasflow web                                          |
  | `d-icon-commit`                 | `d-icon-git-commit`                      | atlasflow web                                          |
  | `d-icon-copy`                   | same                                     | kit, atlasflow web                                     |
  | `d-icon-credit-card`            | same                                     | kitchen, atlasflow web                                 |
  | `d-icon-cube`                   | `d-icon-box`                             | atlasflow web                                          |
  | `d-icon-cube-transparent`       | `d-icon-box`                             | atlasflow ship                                         |
  | `d-icon-database`               | same                                     | atlasflow web, atlasflow ship                          |
  | `d-icon-door-open`              | same                                     | kitchen, momentso                                      |
  | `d-icon-dots`                   | `d-icon-more-horizontal`                 | kit, kitchen, atlasflow web, momentso, vendor-ui       |
  | `d-icon-dots-vertical`          | `d-icon-more-vertical`                   | momentso                                               |
  | `d-icon-envelope`               | `d-icon-mail`                            | kitchen, atlasflow web                                 |
  | `d-icon-eye`                    | same                                     | kit                                                    |
  | `d-icon-eye-slash`              | `d-icon-eye-off`                         | kit                                                    |
  | `d-icon-file`                   | same                                     | atlasflow web                                          |
  | `d-icon-filter`                 | same                                     | kitchen                                                |
  | `d-icon-fingerprint`            | `d-icon-fingerprint-pattern`             | atlasflow web                                          |
  | `d-icon-folder`                 | same                                     | kitchen, momentso                                      |
  | `d-icon-gear`                   | `d-icon-settings`                        | kitchen, atlasflow web, momentso                       |
  | `d-icon-github`                 | none, brand mark: keep an app-owned icon | atlasflow web                                          |
  | `d-icon-globe`                  | same                                     | kitchen, atlasflow web                                 |
  | `d-icon-grid`                   | same                                     | atlasflow web, atlasflow ship                          |
  | `d-icon-house`                  | `d-icon-home`                            | atlasflow ship                                         |
  | `d-icon-inbox`                  | same                                     | kit, kitchen                                           |
  | `d-icon-key`                    | same                                     | atlasflow web                                          |
  | `d-icon-layout-left`            | `d-icon-sidebar`                         | kitchen                                                |
  | `d-icon-link`                   | same                                     | kitchen                                                |
  | `d-icon-link-slash`             | `d-icon-link-off`                        | atlasflow web                                          |
  | `d-icon-lock`                   | same                                     | kitchen                                                |
  | `d-icon-magnifier`              | `d-icon-search`                          | kit, kitchen, atlasflow web, atlasflow ship, vendor-ui |
  | `d-icon-media-play`             | `d-icon-play`                            | momentso                                               |
  | `d-icon-media-stop`             | `d-icon-stop`                            | momentso                                               |
  | `d-icon-message`                | `d-icon-message-circle`                  | atlasflow web                                          |
  | `d-icon-microchip`              | same                                     | atlasflow web, atlasflow ship                          |
  | `d-icon-minus`                  | same                                     | kit, atlasflow web                                     |
  | `d-icon-monitor`                | same                                     | kitchen, atlasflow web, vendor-ui                      |
  | `d-icon-moon`                   | same                                     | kitchen, atlasflow web, vendor-ui                      |
  | `d-icon-office`                 | `d-icon-building-complex`                | momentso                                               |
  | `d-icon-pen-writing`            | `d-icon-pen-line`                        | kitchen                                                |
  | `d-icon-plus`                   | same                                     | kit, kitchen, atlasflow web, momentso                  |
  | `d-icon-queue`                  | same                                     | atlasflow web                                          |
  | `d-icon-receipt`                | same                                     | atlasflow web                                          |
  | `d-icon-rocket`                 | same                                     | atlasflow web                                          |
  | `d-icon-scale`                  | same                                     | atlasflow web                                          |
  | `d-icon-server`                 | same                                     | atlasflow web, atlasflow ship                          |
  | `d-icon-shield-check`           | same                                     | atlasflow web                                          |
  | `d-icon-sliders`                | same                                     | atlasflow web                                          |
  | `d-icon-square-arrow-up-right`  | same                                     | atlasflow web                                          |
  | `d-icon-stack`                  | `d-icon-layers`                          | atlasflow ship                                         |
  | `d-icon-star`                   | same                                     | kitchen, atlasflow web                                 |
  | `d-icon-stopwatch`              | `d-icon-timer`                           | momentso                                               |
  | `d-icon-sun`                    | same                                     | kitchen, atlasflow web, vendor-ui                      |
  | `d-icon-table-cols`             | `d-icon-columns-3`                       | kitchen                                                |
  | `d-icon-trash`                  | same                                     | kitchen, momentso                                      |
  | `d-icon-triangle-warning`       | `d-icon-warning`                         | kitchen, atlasflow web                                 |
  | `d-icon-upload`                 | same                                     | atlasflow web                                          |
  | `d-icon-user`                   | same                                     | kitchen, atlasflow web                                 |
  | `d-icon-user-plus`              | same                                     | kitchen                                                |
  | `d-icon-users`                  | same                                     | kit, kitchen, atlasflow web, momentso                  |
  | `d-icon-wrench-screwdriver`     | `d-icon-toolbox`                         | atlasflow ship                                         |
  | `d-icon-xmark`                  | `d-icon-close`                           | kit, kitchen, atlasflow web                            |

- New `d-code`: monospace text as a block for commands, config and output, or `inline` in running text. Takes
  `copyable`, `wrap`, `line-numbers`, `highlight` (line numbers to mark) and `highlight-tone` (any tone, `accent` by
  default).

- Fix: `d-scroll-area` no longer fades its bottom and right edges when the content fits. It measures once mounted and
  when the content changes size.

- `d-loader` takes `variant="grid"`: a 3×3 grid of dots that pulse in a diagonal wave.

- `d-link` takes `variant="plain"` (keeps the text color, underlines on hover) and `truncate`. `to` is optional;
  without it the text renders unlinked.

- Breaking: `d-switch` drops `size`; there is one size. Remove `size="sm"`.

- Breaking: `d-link` opens `http(s)` URLs in a new tab by default. Pass `:new-tab="false"` to keep the old behavior.

- New `bg-tint-inverse-subtle`, `bg-tint-inverse` and `bg-tint-inverse-strong`: the tint overlays for inverted surfaces
  like primary. Radix's black and white alpha scales back them (`--radix-black-a*`, `--radix-white-a*`).

- Solid `d-button`s keep their fill on hover and press and lay a tint over it (the inverse tint on primary), instead of
  switching to the `*-strong` fill and fading to 90% opacity.

- `d-button` takes `spread="center"`: full width with the label centered, e.g. for a form's submit.

- Breaking: `bg-primary-strong` is gone. For a hover on a primary fill, lay `bg-tint-inverse` over it.

- `d-segmented` and `d-tabs-list` (line, pill and plain) slide the selection from item to item. Pass
  `static` to switch it in place.

- `d-segmented` and pill tabs: the track is as tall as a control (`h-8`, `h-7` for `sm`) and the selected item fills
  its slot edge to edge instead of sitting inset.

- Line tabs: the underline sits centered on the hairline below the tabs.

- New `d-table` with header, body, footer, row, head, cell, primary action, status and selection bar parts, plus
  `useTableSort()` and `useTableSelection()` for the state a data table keeps.

- New `d-dropdown-checkbox-item` for options that turn on and off, e.g. which columns a table shows.

- `d-app-shell` takes `variant="flat"`: no raised content panel, sidebar and content meet at a line. `inset` stays the
  default.

- `d-sidebar-link` insets its tint while pressed, like `d-button`.

- `d-scroll-area` shows its scrollbars only while scrolling by default (`type="scroll"`); pass `type="hover"` for the old behavior.

- `d-dropdown-item` and `d-context-menu-item` take every `d-button` tone, and the leading icon follows the tone.

- Breaking: `d-badge` drops `size`; there is one size.

- Breaking: `d-button` drops `size="lg"`; use `md`.

- Breaking: `d-icon` is gone; each icon is its own component. `<d-icon name="x">` → `<d-icon-x>`. The `filled` prop
  goes away (add `[&_*]:fill-current` where you need a filled outline).
- Breaking: `d-banner` no longer shows a default icon per tone and drops the `icon` prop and `#icon` slot. Put an
  icon in `#leading`, like on `d-button`: `<template #leading><d-icon-info /></template>`.
- Breaking: `d-sidebar-link` and `d-empty-state` drop the `icon` prop. Pass the icon as an element instead:
  `<template #leading><d-icon-inbox /></template>` on `d-sidebar-link` (its `#icon` slot is now `#leading`),
  `<template #icon><d-icon-inbox /></template>` on `d-empty-state`.
- Breaking: the `chevron-*` icons (`chevron-down`, `chevron-left`, `chevron-right`, `chevron-expand-y`) are gone. Use
  `<d-chevron-down>`, `<d-chevron-left>`, `<d-chevron-right>` and `<d-chevron-up-down>` (plus `<d-chevron-up>`); they
  draw a smaller glyph on a 16px grid.
- Breaking: `d-spinner` is now `d-loader`, so other loader shapes can join as variants. Rename the tag; `size` and
  `label` are unchanged, and `variant` defaults to `spinner`.
- `d-tooltip` takes `reference` and `v-model:open`, so one tooltip can follow many targets (e.g. a large grid).
- `useTheme()` stores the theme in a cookie (`dokedu-theme`) instead of localStorage, so the server renders the right
  theme. A theme picked before this resets to auto once.

- Breaking: `material-*` utilities no longer set a border radius. Add the radius they used to set next to each
  material in your app: `rounded-lg` for `material-base`, `material-small` and `material-tooltip`; `rounded-xl` for
  `material-medium`, `material-large`, `material-menu` and `material-modal`; `rounded-2xl` for `material-fullscreen`.

- `d-toast-viewport` takes a `mode`. `stack` (the default) collapses toasts into one pile that expands while hovered or
  focused (`visible-toasts`, `gap`). `dedup` lists them and, when a toast with the same title and tone is already
  open, pulses it and restarts its timer instead of adding another. `toast.success()`, `toast.danger()`,
  `toast.warning()` and `toast.info()` take a title and the other options; `toast({ ... })` works as before.
- `d-toast-viewport` no longer caps toasts at 3 by default, since the stack keeps them compact. Pass `:limit="3"` to keep
  older toasts waiting hidden as before.

## 0.1.0

- First release: tokens, the Tailwind module, the kitchen and the first `d-*` components.
