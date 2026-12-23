//! A monochrome illustration drawn from the application's asset source.
use super::layout::fg_color;
use crate::{theme::colors, tokens::Fg};
use foundation::{Layout, LayoutStyle};
use gpui_kit::{App, IntoElement, RenderOnce, Styled, Window, svg};

#[derive(IntoElement)]
pub struct Artwork {
    path: &'static str,
    color: Fg,
    layout: LayoutStyle,
}

impl Artwork {
    pub fn new(path: &'static str) -> Self {
        Self { path, color: Fg::Strong, layout: LayoutStyle::default() }
    }

    pub fn color(mut self, color: Fg) -> Self {
        self.color = color;
        self
    }
}

impl Layout for Artwork {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Artwork {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.layout.apply(svg().path(self.path).flex_none().text_color(fg_color(&colors(window, cx), self.color)))
    }
}
