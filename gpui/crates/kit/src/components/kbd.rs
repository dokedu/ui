//! Keycaps for a keyboard shortcut. Modifier names turn into their symbols; `mod` is ⌘ on macOS and Ctrl
//! elsewhere.
//!
//! ```ignore
//! Kbd::new(["mod", "k"])
//! Kbd::new(["shift", "alt", "n"]).size(Size::Sm)
//! Kbd::text("/")                                    // one cap, shown as written
//! Button::new("search", "Search").trailing(Kbd::new(["mod", "k"]))
//! ```

use gpui_kit::{App, Div, IntoElement, ParentElement as _, Pixels, RenderOnce, SharedString, Styled, Window, div, px};
use strata::{Layout, LayoutStyle, edge};

use crate::theme::{Colors, colors};
use crate::tokens::{Radius, Size};

/// What a key name shows on its cap.
pub(crate) fn key_label(key: &str) -> SharedString {
    let lower = key.to_lowercase();
    let symbol = match lower.as_str() {
        "mod" => {
            if cfg!(target_os = "macos") {
                "⌘"
            } else {
                "Ctrl"
            }
        }
        "meta" | "cmd" | "command" => "⌘",
        "shift" => "⇧",
        "alt" | "option" => "⌥",
        "ctrl" | "control" => "⌃",
        "enter" | "return" => "↵",
        "backspace" => "⌫",
        "delete" => "⌦",
        "tab" => "⇥",
        "escape" | "esc" => "Esc",
        "space" => "Space",
        "up" | "arrowup" => "↑",
        "down" | "arrowdown" => "↓",
        "left" | "arrowleft" => "←",
        "right" | "arrowright" => "→",
        _ if key.chars().count() == 1 => return key.to_uppercase().into(),
        _ => return SharedString::from(key.to_owned()),
    };
    symbol.into()
}

/// One keycap. `Md` is 20px tall, `Sm` 16px.
pub(crate) fn cap(c: &Colors, label: SharedString, size: Size) -> Div {
    let (height, pad, text, radius): (Pixels, Pixels, Pixels, Pixels) = match size {
        Size::Sm | Size::Inline => (px(16.), px(2.), px(10.), Radius::Sm.px()),
        _ => (px(20.), px(4.), px(12.), Radius::Md.px()),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(height)
        .min_w(height)
        .px(pad)
        .rounded(radius)
        .bg(c.tint_subtle)
        .shadow(vec![edge(1., c.shadow_ring)])
        .text_color(c.fg_subtle)
        .text_size(text)
        .line_height(text)
        .font_family("Inter")
        .whitespace_nowrap()
        .child(crate::components::wrapped_text::label(label, false))
}

/// Keycaps in a row, 2px apart.
pub(crate) fn caps(c: &Colors, labels: &[SharedString], size: Size) -> Div {
    div().flex().flex_none().items_center().gap(px(2.)).children(labels.iter().map(|l| cap(c, l.clone(), size)))
}

/// Keycaps for a shortcut.
#[derive(IntoElement, Clone)]
pub struct Kbd {
    labels: Vec<SharedString>,
    size: Size,
    layout: LayoutStyle,
}

impl Kbd {
    /// One cap per key name. Modifiers and arrows become symbols; single letters are uppercased.
    pub fn new<K: AsRef<str>>(keys: impl IntoIterator<Item = K>) -> Self {
        Self::build(keys.into_iter().map(|k| key_label(k.as_ref())).collect())
    }
    /// A single cap showing the text as written, like `/` or `?`.
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self::build(vec![text.into()])
    }
    fn build(labels: Vec<SharedString>) -> Self {
        Self { labels, size: Size::Md, layout: LayoutStyle::default() }
    }
    /// `Md` (20px) or `Sm` (16px).
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Lg => Size::Md,
            Size::Inline => Size::Sm,
            other => other,
        };
        self
    }
    pub(crate) fn into_labels(self) -> Vec<SharedString> {
        self.labels
    }
}

impl Layout for Kbd {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Kbd {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        self.layout.apply(caps(&c, &self.labels, self.size))
    }
}

#[cfg(test)]
mod tests {
    use super::key_label;

    #[test]
    fn key_names_become_symbols() {
        assert_eq!(key_label("shift").as_ref(), "⇧");
        assert_eq!(key_label("k").as_ref(), "K");
        assert_eq!(key_label("Esc").as_ref(), "Esc");
        assert_eq!(key_label("up").as_ref(), "↑");
        assert_eq!(key_label("F5").as_ref(), "F5");
    }
}
