//! A filled triangle for menus, submenus and disclosure toggles, the same size as a chevron.
//!
//! ```ignore
//! Caret::new(ChevronDirection::Down)
//! Caret::new(ChevronDirection::Right).color(Fg::Weak)
//! ```

use foundation::{Layout, LayoutStyle};
use gpui_kit::{App, IntoElement, RenderOnce, Styled, Window, svg};

use crate::components::icon::{ChevronDirection, ICON_SIZE};
use crate::components::layout::fg_color;
use crate::theme::colors;
use crate::tokens::Fg;

#[derive(IntoElement)]
pub struct Caret {
    direction: ChevronDirection,
    color: Fg,
    layout: LayoutStyle,
}

impl Caret {
    /// Points up, down, left or right; `UpDown` draws down.
    pub fn new(direction: ChevronDirection) -> Self {
        Self { direction, color: Fg::Subtle, layout: LayoutStyle::default() }
    }
    pub fn color(mut self, color: Fg) -> Self {
        self.color = color;
        self
    }
    pub(crate) fn path(direction: ChevronDirection) -> &'static str {
        match direction {
            ChevronDirection::Up => "internal/caret-up-filled.svg",
            ChevronDirection::Down | ChevronDirection::UpDown => "internal/caret-down-filled.svg",
            ChevronDirection::Left => "internal/caret-left-filled.svg",
            ChevronDirection::Right => "internal/caret-right-filled.svg",
        }
    }
}

impl Layout for Caret {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Caret {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        self.layout.apply(
            svg().path(Self::path(self.direction)).size(ICON_SIZE).flex_none().text_color(fg_color(&c, self.color)),
        )
    }
}
