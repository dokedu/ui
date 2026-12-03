# Dokedu UI

Design tokens and `d-*` components. Built on Vue, Tailwind CSS and reka-ui, with
[Dokedu Icons](https://github.com/dokedu/icons).

## Use

```sh
pnpm add @dokedu/ui
```

**Nuxt** (a layer):

```ts
// nuxt.config.ts
export default defineNuxtConfig({ extends: ["@dokedu/ui/nuxt"] })
```

- One package, one entry per platform (`/nuxt` today). New platforms are added as new entries, so existing imports
  never change.

## Work on the kit

- `nuxt/` is the Nuxt layer: `app/` (components, composables, tokens) and `modules/`.
- `mise run dev` opens the kitchen (`playground/`) with every component.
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
