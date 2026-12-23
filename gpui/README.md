# Dokedu UI for GPUI

The native Rust workspace lives alongside the Vue kit. `crates/foundation` provides layout, spacing, color math and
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

The default uses Inter with 14px body text. To match a desktop app's native 13pt controls, call
`dokedu_ui::set_typography(dokedu_ui::Typography::NATIVE, cx)` after initialization. This updates
existing windows too. You can also choose `UiFont` and `BodySize` independently. Compact body text
keeps the same line boxes, control heights and icon sizes.

```rust
use dokedu_ui::prelude::*;

let save = Button::new("save", "Save").variant(Variant::Solid);
```

Compose kit components and choose their public props. Add missing behavior or appearance to the shared component.
[Contributor rules](AGENTS.md) describe the layout API and compile-time checks.

## Shared assets

- `crates/theme` generates four semantic palettes in Rust from background, accent and contrast.
  `set_theme` assigns a light/dark pair. `set_window_theme` overrides it for one window.
  The selected background sets brightness independently of the appearance slot.
- Cargo tests compare the generator against frozen Vue sRGB results. To update them, run
  `node scripts/parity/theme.mjs /path/to/ui-themes > crates/theme/tests/vue.txt` from `gpui/`
  with Playwright installed in the Vue checkout. Only fixture updates need a browser.
- `mise run gpui:assets` reads the installed `@dokedu/icons` package after `pnpm install --frozen-lockfile`.
  Commit the icon snapshot for native builds. `mise run gpui:assets:check` detects drift.

For side-by-side captures, start the Vue kitchen with `mise run dev`, then run
`cd gpui && scripts/parity/compare.sh light button` on macOS with Chrome installed.
Review the images under `target/parity`. Visual parity needs review when either implementation changes.

## Compare the initial viewport

Run `mise run gpui:build` and start the Vue kitchen with `mise run dev`. From `gpui/`, on a Mac with a
2× display, Chrome, `swiftc` and `uv`:

```sh
for scheme in light dark; do
  DOKEDU_VIEWPORT=1 node scripts/parity/dokedu.mjs target/vue "$scheme" overview button app-shell
done
uv run --with numpy --with Pillow python scripts/parity/viewport.py overview button app-shell
```

Omit the slugs on the Python command to compare all light/dark pairs in `target/vue`. The script launches
one off-screen kitchen at a time. `target/native/metrics.csv` records mean absolute sRGB channel error
(0–255) and the percentage of pixels where any channel differs by more than 16. The last column excludes
the header and sidebar. These measurements cover the initial 1280×880 viewport. Check open states,
scrolling, motion and keyboard behavior separately. Use `COMPARE_ONLY=1` to rescore existing captures.
