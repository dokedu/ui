# Dokedu UI

Design tokens and `d-*` components. Built on Vue, Tailwind CSS and reka-ui, with
[Dokedu Icons](https://github.com/dokedu/icons).

## Use

```sh
pnpm add @dokedu/ui
```

### Vue

Import components by name and load the stylesheet once. The package ships Vue 3.5 single-file components.

```vue
<script setup lang="ts">
import { DButton, DField, DInput } from "@dokedu/ui/vue"
import "@dokedu/ui/style.css"
</script>

<template>
  <DField label="Name"><DInput /></DField>
  <DButton type="submit">Save</DButton>
</template>
```

- In Vite, use `@vitejs/plugin-vue` and `@tailwindcss/vite` (Tailwind 4). For SSR, set
  `ssr.noExternal: ["@dokedu/ui", "@dokedu/icons"]` so Vite compiles the `.vue` files.
- Links use Vue Router when installed. Without a router, pass a URL string to `to`.
- The standalone stylesheet builds the two default themes with Tailwind. To switch themes at runtime,
  set a style element’s text to `":root{" + themeStyles(colors) + "}"`, importing `themeStyles` from
  `@dokedu/ui/vue`. Pass `{ background, accent, contrast }` with six-digit hex colors and contrast from 0 to 100.

### Nuxt

```ts
// nuxt.config.ts
export default defineNuxtConfig({ extends: ["@dokedu/ui/nuxt"] })
```

The layer registers the same components, composables and styles automatically. It uses `NuxtLink` for navigation
and cookies for the theme and sidebar. `useTheme()` selects light, dark or auto. Set `useThemeColors().value`
to a pair of themes to customize them. The background determines each surface’s brightness.

## Work on the kit

- `vue/` holds the shared components, composables and tokens. Export new components from `vue/index.ts`.
- `nuxt/` registers them in Nuxt. `mise run typecheck` checks Vue without Nuxt globals first, then the kitchen.
- `mise run dev` opens the kitchen (`playground/`) with every component.
- After `pnpm exec playwright install --only-shell chromium` and `mise run build`, run `mise run theme:check`.
  Or set `THEME_URL` to a local kitchen. Limit pages with `THEME_ROUTES=button,select,input,dialog`.
  Chromium compares initial desktop views against frozen 2.1 sRGB tokens on the same DOM.
  See `.data/theme-check/` for the report and differing screenshots. A change above 16 in any RGB channel
  over more than 1% of a viewport fails. Separate checks cover button states, keyboard focus, overlays,
  sidebar consistency and nested layer palettes. `contrast.json` flags ratios under 4.5:1 for review.
  The generator follows the theme’s foreground choice even where it falls below 4.5:1.
  This does not compare changes to the underlying layout or CSS.
- `AGENTS.md` has the tokens, conventions and how to add a component.
- `CHANGELOG.md` lists breaking changes and how to migrate.

## Deploy the kitchen

- Atlasflow project `dokedu-ui-site` builds the root `Dockerfile` from `main`.
- The container serves the kitchen under `/ui/` on port 3000. Local development still uses `/`.
- `dokedu/website` proxies `https://dokedu.com/ui/` to the project's stable Atlasflow domain.

## Release

- Versions start at 2.0.0 (0.x and 1.x on npm are an old, deprecated package) and follow semver: breaking changes bump
  the major, with a migration note in `CHANGELOG.md`. `scripts/check-version.ts` blocks anything below 2.0.0.
- Bump `version` in `package.json`, commit, then `gh release create v2.x.y`. The
  [publish workflow](.github/workflows/publish.yml) checks format, lint, types and the kitchen build, then publishes to
  npm with trusted publishing (OIDC, no stored tokens). `scripts/check-pack.ts` fails the publish unless the tarball
  holds exactly the git-tracked files listed in `package.json` `files`.

## License

MIT
