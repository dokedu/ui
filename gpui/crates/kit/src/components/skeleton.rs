//! A placeholder shape while content loads. Size it with `Layout`; it pulses unless motion is reduced.
//!
//! ```ignore
//! Skeleton::block().w(px(96.)).h(px(64.))
//! Skeleton::text().w(px(160.))
//! Skeleton::circle().w(px(32.))
//! ```

use foundation::{Layout, LayoutStyle};
use gpui_kit::{App, IntoElement, RenderOnce, Styled, Window, div, px};

use crate::components::motion::pulse;
use crate::theme::colors;
use crate::tokens::Radius;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Block,
    Text,
    Circle,
}

#[derive(IntoElement)]
pub struct Skeleton {
    shape: Shape,
    layout: LayoutStyle,
}

impl Skeleton {
    /// A rounded box. Give it a width and height.
    pub fn block() -> Self {
        Self { shape: Shape::Block, layout: LayoutStyle::default() }
    }
    /// A line of text: 14px tall, fully rounded. Give it a width.
    pub fn text() -> Self {
        Self { shape: Shape::Text, layout: LayoutStyle::default() }
    }
    /// A circle, for avatars. Give it a width; the height follows.
    pub fn circle() -> Self {
        Self { shape: Shape::Circle, layout: LayoutStyle::default() }
    }
}

impl Layout for Skeleton {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Skeleton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let el = div().flex_none().bg(c.tint);
        let el = match self.shape {
            Shape::Block => el.rounded(Radius::Lg.px()),
            Shape::Text => el.h(px(14.)).rounded(Radius::Full.px()),
            Shape::Circle => el.aspect_ratio(1.).rounded(Radius::Full.px()),
        };
        pulse("skeleton-pulse", self.layout.apply(el), 1., cx)
    }
}
