//! An icon on a tinted square, standing in for a picture: a team in a hover card, a file type in a list.
//!
//! ```ignore
//! IconSquare::new(Icon::Users)
//! ```

use foundation::{Layout, LayoutStyle};
use gpui_kit::{App, IntoElement, ParentElement as _, RenderOnce, Styled as _, Window, div, px};

use crate::components::icon::{Icon, icon_svg};
use crate::theme::colors;
use crate::tokens::Radius;

#[derive(IntoElement)]
pub struct IconSquare {
    icon: Icon,
    layout: LayoutStyle,
}

impl IconSquare {
    pub fn new(icon: Icon) -> Self {
        Self { icon, layout: LayoutStyle::default() }
    }
}

impl Layout for IconSquare {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for IconSquare {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        // Dokedu: `size-9 rounded-lg bg-tint text-neutral-subtle`, a 16px icon
        let tile = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(36.))
            .rounded(Radius::Lg.px())
            .bg(c.tint)
            .child(icon_svg(self.icon.path(), c.fg_subtle));
        self.layout.apply(tile)
    }
}
