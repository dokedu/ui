//! A box the user can make narrower or wider by dragging its bottom-right corner, like CSS `resize: x`.
//! For demos and previews of content that adapts to its width (a breadcrumb folding its items). A 1px
//! subtle border, 8px padding, content clipped.
//!
//! ```ignore
//! ResizeBox::new("preview").width(px(448.)).min_width(px(96.)).child(Breadcrumb::new("trail")...)
//! ```

use foundation::{Layout, LayoutStyle, edge};
use gpui_kit::{
    AnyElement, App, CursorStyle, ElementId, InteractiveElement as _, IntoElement, MouseButton, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, RenderOnce, Styled, Window, base::TestSupportExt as _, canvas, div, px, svg,
};
use smallvec::SmallVec;

use crate::theme::colors;
use crate::tokens::Radius;

#[derive(Default)]
struct Drag {
    /// The width the user dragged to; `None` until the first drag.
    width: Option<Pixels>,
    /// Pointer x and box width when the drag started.
    start: Option<(Pixels, Pixels)>,
}

#[derive(IntoElement)]
pub struct ResizeBox {
    id: ElementId,
    width: Pixels,
    min_width: Pixels,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl ResizeBox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            width: px(448.),
            min_width: px(96.),
            children: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    /// The starting width; it never grows past its container. 448px by default.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
    /// How narrow dragging can make it. 96px by default.
    pub fn min_width(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }
}

impl Layout for ResizeBox {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for ResizeBox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ResizeBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let drag = window
            .use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "drag".into()), cx, |_, _| Drag::default());
        let width = drag.read(cx).width.unwrap_or(self.width).max(self.min_width);
        let dragging = drag.read(cx).start.is_some();
        let min_width = self.min_width;

        let grip = {
            let drag = drag.clone();
            div()
                .id(ElementId::NamedChild(self.id.clone().into(), "grip".into()))
                .absolute()
                .right_0()
                .bottom_0()
                .size(px(12.))
                .flex()
                .items_end()
                .justify_end()
                .cursor(CursorStyle::ResizeLeftRight)
                .test_support()
                .child(svg().path("internal/resize-grip.svg").size(px(8.)).m(px(2.)).text_color(c.fg_weak))
                .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                    cx.stop_propagation();
                    drag.update(cx, |d, cx| {
                        d.start = Some((event.position.x, width));
                        cx.notify();
                    });
                })
        };

        let mut root = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .w(width)
            .max_w_full()
            .min_w(min_width)
            .overflow_hidden()
            .rounded(Radius::Lg.px())
            .shadow(vec![edge(1., c.border_subtle)])
            // 8px padding inside a 1px border (drawn as an inset edge, so it takes no layout room)
            .p(px(9.))
            .children(self.children)
            .child(grip)
            .test_support();
        if dragging {
            // While dragging, follow the pointer anywhere in the window until the button comes up
            root = root.child(
                canvas(
                    |_, _, _| {},
                    move |_, _, window, _| {
                        let on_move = drag.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, _, _, cx| {
                            on_move.update(cx, |d, cx| {
                                if let Some((x, start)) = d.start {
                                    d.width = Some((start + event.position.x - x).max(min_width));
                                    cx.notify();
                                }
                            });
                        });
                        let on_up = drag.clone();
                        window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                            on_up.update(cx, |d, cx| {
                                d.start = None;
                                cx.notify();
                            });
                        });
                    },
                )
                .absolute()
                .size_0(),
            );
        }
        self.layout.apply(root)
    }
}
