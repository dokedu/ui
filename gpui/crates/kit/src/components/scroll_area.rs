//! A scroll container with thin overlay scrollbars that look the same on every OS and take no space, on
//! gpui-base's Scrollbar. Give it a height (or max height) through `Layout`.
//!
//! ```ignore
//! ScrollArea::new("members").h(px(192.)).w(px(256.)).child(Stack::column().p(Space::S2).children(rows))
//! ScrollArea::new("cards").horizontal().w(px(320.)).child(Stack::row().gap(Space::S2).children(cards))
//! ScrollArea::new("grid").both().always().h(px(192.)).child(grid)
//! ```

use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, ScrollHandle,
    StatefulInteractiveElement as _, Styled, Window, base, div, px,
};
use smallvec::SmallVec;
use strata::{Layout, LayoutStyle};

use crate::theme::colors;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    Vertical,
    Horizontal,
    Both,
}

#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    axis: Axis,
    always: bool,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl ScrollArea {
    /// Scrolls vertically.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Vertical,
            always: false,
            children: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    /// Scrolls sideways instead.
    pub fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }
    /// Scrolls in both directions.
    pub fn both(mut self) -> Self {
        self.axis = Axis::Both;
        self
    }
    /// Keeps the scrollbars showing. By default they appear while hovering or scrolling.
    pub fn always(mut self) -> Self {
        self.always = true;
        self
    }
}

impl Layout for ScrollArea {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for ScrollArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let handle = window
            .use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "scroll".into()), cx, |_, _| {
                ScrollHandle::new()
            })
            .read(cx)
            .clone();
        let viewport = div().id(self.id.clone()).size_full().flex().track_scroll(&handle);
        let viewport = match self.axis {
            Axis::Vertical => viewport.flex_col().overflow_y_scroll(),
            Axis::Horizontal => viewport.flex_row().overflow_x_scroll(),
            Axis::Both => viewport.flex_col().overflow_scroll(),
        }
        .children(self.children);

        // A 10px track with 2px of room around a 6px thumb, in the neutral fills
        let (thumb, thumb_hover) = (c.neutral_fill[0], c.neutral_fill[1]);
        let bar = base::Scrollbar::new(&handle)
            .id(ElementId::NamedChild(self.id.clone().into(), "scrollbar".into()))
            .axis(match self.axis {
                Axis::Vertical => base::ScrollbarAxis::Vertical,
                Axis::Horizontal => base::ScrollbarAxis::Horizontal,
                Axis::Both => base::ScrollbarAxis::Both,
            })
            .mode(if self.always { base::ScrollbarMode::Always } else { base::ScrollbarMode::Hover })
            .styles(move |styles| {
                styles
                    .track(|s| s.width(px(10.)))
                    .thumb(|s| s.width(px(6.)).inset(px(2.)).radius(px(3.)).min_length(px(24.)).bg(thumb))
                    .thumb_hover(|s| s.width(px(6.)).bg(thumb_hover))
                    .thumb_active(|s| s.width(px(6.)).bg(thumb_hover))
            });

        let root = div().relative().flex().flex_col().min_h_0().min_w_0().overflow_hidden().child(viewport).child(bar);
        self.layout.apply(root)
    }
}
