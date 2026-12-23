//! An eight-pixel target centered on a relative parent's edge. The caller owns the panel size.
use crate::theme::colors;
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, CursorStyle, ElementId, InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseMoveEvent,
    MouseUpEvent, ParentElement as _, Pixels, Point, RenderOnce, SharedString, Styled, Window,
    base::TestSupportExt as _, canvas, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResizeEdge {
    Left,
    Right,
    Top,
    Bottom,
}
impl ResizeEdge {
    fn horizontal(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
    fn delta(self, p: Point<Pixels>) -> Pixels {
        match self {
            Self::Left => -p.x,
            Self::Right => p.x,
            Self::Top => -p.y,
            Self::Bottom => p.y,
        }
    }
    fn key(self, key: &str, shift: bool) -> Option<Pixels> {
        let step = px(if shift { 64. } else { 16. });
        let forward = match (self.horizontal(), key) {
            (true, "up") | (false, "left") => false,
            (true, "down") | (false, "right") => true,
            _ => return None,
        };
        Some(if forward == matches!(self, Self::Right | Self::Bottom) { step } else { -step })
    }
}
type Resize = Rc<dyn Fn(&Pixels, &mut Window, &mut App)>;
#[derive(IntoElement)]
pub struct ResizeHandle {
    id: SharedString,
    edge: ResizeEdge,
    value: Pixels,
    min: Pixels,
    max: Pixels,
    change: Resize,
    highlight: bool,
    bordered: bool,
    layout: LayoutStyle,
}
impl ResizeHandle {
    pub fn new(
        id: impl Into<SharedString>,
        value: Pixels,
        min: Pixels,
        max: Pixels,
        change: impl Fn(&Pixels, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            edge: ResizeEdge::Right,
            value,
            min,
            max: max.max(min),
            change: Rc::new(change),
            highlight: true,
            bordered: false,
            layout: LayoutStyle::default(),
        }
    }
    pub fn edge(mut self, edge: ResizeEdge) -> Self {
        self.edge = edge;
        self
    }
    pub fn highlight_on_hover(mut self, on: bool) -> Self {
        self.highlight = on;
        self
    }
    pub fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }
}
impl Layout for ResizeHandle {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}
impl RenderOnce for ResizeHandle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let id = ElementId::Name(self.id.clone());
        let drag = window.use_keyed_state(ElementId::NamedChild(id.clone().into(), "drag".into()), cx, |_, _| {
            None::<(Pixels, Pixels)>
        });
        let focus = window
            .use_keyed_state(ElementId::NamedChild(id.clone().into(), "focus".into()), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let active = focus.is_focused(window) && window.last_input_was_keyboard();
        let dragging = drag.read(cx).is_some();
        let group = SharedString::from(format!("resize-{}", drag.entity_id()));
        let edge = self.edge;
        let (value, min, max) = (self.value, self.min, self.max);
        let thickness = px(if active { 2. } else { 1. });
        let accent = c.accent.solid;
        let line = div()
            .flex_none()
            .when(edge.horizontal(), |d| d.w_full().h(thickness))
            .when(!edge.horizontal(), |d| d.h_full().w(thickness))
            .when(self.bordered, |d| d.bg(c.border_subtle))
            .when(self.highlight, |d| d.group_hover(group.clone(), move |s| s.bg(accent)))
            .when(self.highlight && dragging, |d| d.bg(accent))
            .when(active, |d| d.bg(c.ring_strong));
        let start = drag.clone();
        let key_change = self.change.clone();
        let mut root = div()
            .id(id)
            .test_support()
            .group(group)
            .absolute()
            .flex()
            .items_center()
            .justify_center()
            .when(edge.horizontal(), |d| d.left_0().right_0().h(px(8.)).cursor(CursorStyle::ResizeUpDown))
            .when(!edge.horizontal(), |d| d.top_0().bottom_0().w(px(8.)).cursor(CursorStyle::ResizeLeftRight))
            .when(edge == ResizeEdge::Top, |d| d.top(px(-4.)))
            .when(edge == ResizeEdge::Right, |d| d.right(px(-4.)))
            .when(edge == ResizeEdge::Bottom, |d| d.bottom(px(-4.)))
            .when(edge == ResizeEdge::Left, |d| d.left(px(-4.)))
            .track_focus(&focus)
            .tab_index(0)
            .on_key_down(move |e: &KeyDownEvent, w, cx| {
                let next = match e.keystroke.key.as_str() {
                    "home" => min,
                    "end" => max,
                    k => {
                        if let Some(step) = edge.key(k, e.keystroke.modifiers.shift) {
                            value + step
                        } else {
                            return;
                        }
                    }
                };
                cx.stop_propagation();
                w.prevent_default();
                key_change(&next.clamp(min, max), w, cx);
            })
            .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                cx.stop_propagation();
                w.focus(&focus, cx);
                start.update(cx, |s, cx| {
                    *s = Some((edge.delta(e.position), value));
                    cx.notify()
                });
            })
            .child(line);
        if dragging {
            let change = self.change;
            root = root.child(
                canvas(
                    |_, _, _| {},
                    move |_, _, w, _| {
                        let moving = drag.clone();
                        w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                            if phase.capture()
                                && let Some((origin, size)) = *moving.read(cx)
                            {
                                change(&(size + edge.delta(e.position) - origin).clamp(min, max), w, cx);
                            }
                        });
                        w.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                            if phase.capture() && e.button == MouseButton::Left {
                                drag.update(cx, |s, cx| {
                                    *s = None;
                                    cx.notify()
                                })
                            }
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
