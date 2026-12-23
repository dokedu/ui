# Dokedu UI for GPUI

A foundation for consistent, agent-friendly UI kits and desktop apps on GPUI. Behavior (focus, keyboard,
accessibility, text editing) comes from `gpui-base`; the foundation adds tokens, layout rules and guardrails; a kit
built on it owns the look; apps compose the kit.

## Layout

- `crates/foundation`: the foundation. Color math (OKLCH mixing, light/dark pairs), the `Space` scale, shadow
  builders, and the `Layout` trait. No components, no colors of its own.
- `crates/theme`: renderer-independent CIE LCH generation for four surface palettes. No dependencies.
- `crates/kit`: the `dokedu-ui` crate. Cached per-window
  semantic tokens (`theme.rs`), public design vocabulary (`tokens.rs`), components (`components/`), icons and
  fonts (`assets/`, embedded by `build.rs`).
- `apps/kitchen`: every component in every variant, size and state. It's an app, so it follows app rules.
- `apps/violations`: deliberate guardrail violations. Never fix them; `scripts/check.sh` asserts they fail.

## Commands

- `./scripts/check.sh`: format, Clippy, all tests, guardrails. Must pass before committing.
- `cargo run`: the kitchen. `KITCHEN_PAGE=<page> KITCHEN_SCHEME=light|dark KITCHEN_OPEN=dialog` pick what it shows
  first, for screenshots without clicks.
- `scripts/screenshot.sh <slug> <light|dark> <out.png> [KITCHEN_OPEN=dialog]`: screenshot one kitchen page. Captures only
  that kitchen's window (by process id), never the whole screen, so it's safe with other kitchens open.
- `scripts/parity/compare.sh <light|dark> <slug>...`: Dokedu's kitchen page (left) next to GPUI's (right), full
  length, split into parts at `target/parity/<slug>-<scheme>-<n>.png`. Needs Dokedu's kitchen at localhost:3000. Use
  `DOKEDU_EVAL='<js>'` (run on the Dokedu page) and `KITCHEN_OPEN=...` (GPUI) to compare open states.
  Never re-read a regenerated image under the same path: image tools may cache by path and show the old one.
  `compare.sh` writes new, timestamped names on every run.
- `scripts/fps.sh <slug> [debug|release]`: median frame time of a kitchen page, redrawing continuously off-screen.
  About 8.3ms is the 120Hz display floor. `KITCHEN_SCROLL_Y=<px>` starts a page scrolled, for screenshots.
- `cargo test -p dokedu-ui --test components`: headless UI tests.
- `./scripts/assets.sh`: sync the icon snapshot from the web workspace.

## Rules for apps (and the kitchen)

- Build screens from kit components: `Screen` at the root, `Stack` and `Surface` for layout, `Text` for text.
  Never `div()`, never a color, never `.bg()`, `.text_color()`, `.rounded()`, `.text_size()`, `.shadow()`.
  Clippy rejects these with a message naming the kit alternative.
- Position and size components through `Layout` (`w`, `h`, `flex_1`, `flex_grow`, `m*`, `absolute`, ...).
  Looks are chosen through props: `variant`, `tone`, `size`, `Fg`, `Material`, `Layer`, `Radius`.
- Spacing only from `Space` (`Space::S4` = 16px). Text sizes only from `TextSize`.
- If the kit can't express a design, change the kit (new prop, token or component), not the app.
- An opt-out needs `#[allow(clippy::disallowed_methods, reason = "...")]`. A bare `allow` is an error.

## Rules for the kit

- Components are `RenderOnce` structs with props. They implement `Layout`, never GPUI's `Styled`, so callers
  can't restyle them. Apply the caller's layout last: `self.layout.apply(root)`.
- Read colors with `theme::colors(window, cx)` inside `render`; never hardcode a color in a component.
- Never draw an outline with a spread shadow: GPUI keeps the element's radius on outer shadows (CSS grows it), so
  corners come out thick and halos don't line up. Material edges, focus rings and halos are `foundation::halo` ring
  elements outside the element (its parent needs `relative`); borders inside a panel are `foundation::edge`.
- `BoxShadow::blur_radius` is a Gaussian sigma, half a CSS blur. Build shadows with `foundation::drop_shadow`, which
  takes CSS values.
- Buttons keep their fill on a surface layer behind the label: hover recolors it, pressing insets it by 1px.
- Shared props stay consistent: `size: Size` (`Lg | Md | Sm`, 36/32/28px), `tone: Tone`, `variant`, `disabled`.
- Build on a `gpui-base` primitive when one exists (Button, Popover, Dialog, Input, ...). It brings keyboard,
  focus and accessibility. Check what it leaves to the caller: base Dialog doesn't move focus into itself, so
  the kit's Dialog does.
- Every component gets a kitchen section showing every variant, size and state, and a headless test for any
  behavior (clicks, keyboard, focus, open/close).
- Text: GPUI's own wrapping measures characters without kerning and rounds widths up, so Inter breaks a word
  early and labels come out up to 1px wide. `Text` wraps through `components/wrapped_text.rs` (kerned, like
  CSS); a component's one-line label goes through `wrapped_text::label`, not a bare string child.
- Icons come from `@dokedu/icons`. Use `Chevron` or a `ChevronDirection` slot for chevrons.

## Performance

- Dependencies build optimized even in debug (`[profile.dev.package."*"]`), and kit/foundation at opt-level 1:
  unoptimized GPUI is too slow to judge UI performance.
- Views re-render on every scroll step and the whole element tree is rebuilt, so cost scales with element count.
  Window long collections: build only the visible items, with spacers for the rest (see `pages/icons.rs`;
  `ScrollHandle::bounds_for_item` reports positions in unscrolled content coordinates).
- Don't give every item in a large collection its own animation state or tooltip: animate only the item that
  needs it (`IconTile::settling`, `Swatch::settling`) and share one tooltip (`TooltipGroup::arrange`).

## Testing

- Headless tests open a real window in GPUI's test platform: `window.click("id")`, `window.press("down")`,
  `window.find("id").bounds()` / `.focused()`. They check behavior and layout, not pixels.
- `window.defer` work runs after the current update. Put each user action in its own `cx.update_window` call,
  like separate turns of the event loop.
- Compile-time guardrails are `compile_fail` doc tests in `crates/kit/src/lib.rs`. When adding one, check that it
  fails for the intended reason, not a typo.

## Environment

- Rust is pinned in `rust-toolchain.toml` (GPUI needs a recent stable).
- Keep the official GPUI runtime pinned. Run checks with `--locked`.
