//! A scroll container with thin overlay scrollbars that look the same on every OS and take no space, on
//! gpui-base's Scrollbar. Give it a height (or max height) through `Layout`.
//!
//! ```ignore
//! ScrollArea::new("members").h(px(192.)).w(px(256.)).child(Stack::column().p(Space::S2).children(rows))
//! ScrollArea::new("cards").horizontal().w(px(320.)).child(Stack::row().gap(Space::S2).children(cards))
//! ScrollArea::new("grid").both().always().h(px(192.)).child(grid)
//! ```

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce,
    ScrollHandle, StatefulInteractiveElement as _, Styled, Window, base, canvas, div, fill, linear_color_stop,
    linear_gradient, point, px, size,
};
use smallvec::SmallVec;

use crate::theme::colors;
use crate::tokens::Layer;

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
    mode: base::ScrollbarMode,
    fade: Option<Layer>,
    handle: Option<ScrollHandle>,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl ScrollArea {
    /// Scrolls vertically.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Vertical,
            mode: base::ScrollbarMode::Scrolling,
            fade: Some(Layer::L1),
            handle: None,
            children: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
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
    /// Show bars while hovering as well as scrolling. By default they appear only while scrolling.
    pub fn on_hover(mut self) -> Self {
        self.mode = base::ScrollbarMode::Hover;
        self
    }
    /// Fade into the specified surface where content continues. Pass None to disable.
    pub fn fade(mut self, layer: Option<Layer>) -> Self {
        self.fade = layer;
        self
    }
    /// Keep the scrollbars showing.
    pub fn always(mut self) -> Self {
        self.mode = base::ScrollbarMode::Always;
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
        let handle = self.handle.unwrap_or_else(|| {
            window
                .use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "scroll".into()), cx, |_, _| {
                    ScrollHandle::new()
                })
                .read(cx)
                .clone()
        });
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
            .mode(self.mode)
            .styles(move |styles| {
                styles
                    .track(|s| s.width(px(10.)))
                    .thumb(|s| s.width(px(6.)).inset(px(2.)).radius(px(3.)).min_length(px(24.)).bg(thumb))
                    .thumb_hover(|s| s.width(px(6.)).bg(thumb_hover))
                    .thumb_active(|s| s.width(px(6.)).bg(thumb_hover))
            });

        // Paint after viewport layout so the first frame and content resizes use current bounds.
        let fade = self.fade.map(|layer| {
            let color = c.layer[layer as usize];
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let offset = handle.offset();
                    let max = handle.max_offset();
                    let mut paint = |rect, angle| {
                        let gradient = linear_gradient(
                            angle,
                            linear_color_stop(color, 0.),
                            linear_color_stop(color.opacity(0.), 1.),
                        );
                        window.paint_quad(fill(rect, gradient));
                    };
                    let (w, h) = (bounds.size.width, bounds.size.height);
                    if self.axis != Axis::Horizontal {
                        let depth = px(24.).min(h / 2.);
                        let (top, bottom) = fade_edges(offset.y, max.y);
                        if top {
                            paint(Bounds::new(bounds.origin, size(w, depth)), 180.);
                        }
                        if bottom {
                            paint(Bounds::new(point(bounds.left(), bounds.bottom() - depth), size(w, depth)), 0.);
                        }
                    }
                    if self.axis != Axis::Vertical {
                        let depth = px(24.).min(w / 2.);
                        let (left, right) = fade_edges(offset.x, max.x);
                        if left {
                            paint(Bounds::new(bounds.origin, size(depth, h)), 90.);
                        }
                        if right {
                            paint(Bounds::new(point(bounds.right() - depth, bounds.top()), size(depth, h)), 270.);
                        }
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full()
        });
        let root = div()
            .relative()
            .flex()
            .flex_col()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(viewport)
            .children(fade)
            .child(bar);
        self.layout.apply(root)
    }
}

fn fade_edges(offset: Pixels, max: Pixels) -> (bool, bool) {
    (offset < px(0.), max + offset > px(0.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_edges_with_more_content_fade() {
        assert_eq!(fade_edges(px(0.), px(0.)), (false, false));
        assert_eq!(fade_edges(px(0.), px(80.)), (false, true));
        assert_eq!(fade_edges(px(-40.), px(80.)), (true, true));
        assert_eq!(fade_edges(px(-80.), px(80.)), (true, false));
    }
}
