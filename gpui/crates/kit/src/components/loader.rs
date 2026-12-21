//! A loading indicator: a turning spinner. Takes a text color; sits next to text or inside a control.
//!
//! ```ignore
//! Loader::new()
//! Loader::new().size(Size::Sm).color(Fg::Tone(Tone::Danger)).label("Saving")
//! Stack::row().gap(Space::S2).child(Loader::new()).child(Text::new("Loading members").color(Fg::Subtle))
//! ```

use std::time::Duration;

use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use strata::{Layout, LayoutStyle};

use crate::components::icon::spinner_sized;
use crate::components::layout::fg_color;
use crate::theme::colors;
use crate::tokens::{Fg, Size};

#[derive(IntoElement)]
pub struct Loader {
    size: Size,
    color: Fg,
    label: SharedString,
    layout: LayoutStyle,
}

impl Loader {
    pub fn new() -> Self {
        Self { size: Size::Md, color: Fg::Default, label: "Loading".into(), layout: LayoutStyle::default() }
    }
    /// `Lg` 20px, `Md` 16px, `Sm` 14px.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
    pub fn color(mut self, color: Fg) -> Self {
        self.color = color;
        self
    }
    /// What is loading, for screen readers. "Loading" unless set.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl Default for Loader {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for Loader {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Loader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let side = match self.size {
            Size::Lg => px(20.),
            Size::Md => px(16.),
            Size::Sm | Size::Inline => px(14.),
        };
        // Reduced motion keeps it turning, slower: a still spinner reads as stuck
        let period = if cx.reduce_motion() { Duration::from_millis(2500) } else { Duration::from_millis(1000) };
        let el = div()
            .id(ElementId::Name(SharedString::from(format!("loader-{}", self.label))))
            .flex()
            .flex_none()
            .size(side)
            .role(gpui_kit::Role::Status)
            .aria_label(self.label)
            .child(spinner_sized(fg_color(&c, self.color), side, period));
        self.layout.apply(el)
    }
}
