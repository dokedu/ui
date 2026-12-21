# Dokedu UI for GPUI

The native Rust workspace lives alongside the Vue kit. `crates/strata` provides layout, spacing, color math and
shadow helpers. `crates/kit` exposes the `dokedu-ui` crate, which owns semantic tokens, typography, component
appearance and interaction. `apps/kitchen` demonstrates the public API.

## Run on macOS

Install Xcode and rustup. Run these tasks from the repository root:

```sh
mise run gpui:dev
mise run gpui:build
mise run gpui:check
```

The kitchen uses the system appearance. To start on a specific page, run
`KITCHEN_PAGE=button KITCHEN_SCHEME=dark mise run gpui:dev`.

The workspace pins GPUI Kit 1.1.0. Its `gpui-pre` feature selects Zed's official
[GPUI 0.3.0](https://github.com/zed-industries/gpui) runtime. Check the active dependency graph with
`cargo tree --locked -p kitchen -i gpui` from this directory.

## Use in a native app

Add `dokedu-ui` from `gpui/crates/kit` and use the same `gpui-kit` settings as this workspace.
Register `dokedu_ui::Assets` on the application and call `dokedu_ui::init(cx)` before opening windows.
See [the kitchen entry point](apps/kitchen/src/main.rs) for setup.

```rust
use dokedu_ui::prelude::*;

let save = Button::new("save", "Save").variant(Variant::Solid);
```

Compose kit components and choose their public props. Add missing behavior or appearance to the shared component.
[Contributor rules](AGENTS.md) describe the layout API and compile-time checks.

## Shared assets

`mise run gpui:assets` reads `vue/assets/css/radix-colors.css` and the installed `@dokedu/icons` package
after `pnpm install --frozen-lockfile`. Commit the generated palette and icon snapshot so Cargo builds work
without Node. `mise run gpui:assets:check` detects drift. Semantic token mapping lives in `crates/kit/src/theme.rs`.

For side-by-side captures, start the Vue kitchen with `mise run dev`, then run
`cd gpui && scripts/parity/compare.sh light button` on macOS with Chrome installed.
Review the images under `target/parity`. Visual parity needs review when either implementation changes.
