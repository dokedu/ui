//! An inset or flat application frame. A narrow window moves navigation into a drawer.
use super::{Button, ContentShell, Drawer, DrawerSide, DrawerSize, Icon, ResizeHandle, Sidebar, Variant};
use crate::theme::colors;
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce, SharedString, Styled,
    Window, base, div, px,
};

#[derive(Default)]
struct State {
    hidden: bool,
    drawer: bool,
    width: Option<Pixels>,
    selection: Option<SharedString>,
}
impl State {
    fn toggle(&mut self, narrow: bool, collapsible: bool) {
        if narrow {
            self.drawer = !self.drawer
        } else if collapsible {
            self.hidden = !self.hidden
        }
    }
}
#[derive(IntoElement)]
pub struct AppShell {
    id: SharedString,
    sidebar: Sidebar,
    content: ContentShell,
    flat: bool,
    shortcut: bool,
    resizable: bool,
    collapsible: bool,
    width: Pixels,
    min: Pixels,
    max: Pixels,
    layout: LayoutStyle,
}
impl AppShell {
    pub fn new(id: impl Into<SharedString>, sidebar: Sidebar, content: ContentShell) -> Self {
        Self {
            id: id.into(),
            sidebar,
            content,
            flat: false,
            shortcut: true,
            resizable: false,
            collapsible: true,
            width: px(256.),
            min: px(160.),
            max: px(480.),
            layout: LayoutStyle::default(),
        }
    }
    pub fn flat(mut self, flat: bool) -> Self {
        self.flat = flat;
        self
    }
    pub fn shortcut(mut self, on: bool) -> Self {
        self.shortcut = on;
        self
    }
    pub fn resizable(mut self, on: bool) -> Self {
        self.resizable = on;
        self
    }
    pub fn collapsible(mut self, on: bool) -> Self {
        self.collapsible = on;
        self
    }
    pub fn sidebar_width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
    pub fn sidebar_limits(mut self, min: Pixels, max: Pixels) -> Self {
        self.min = min;
        self.max = max.max(min);
        self
    }
}
impl Layout for AppShell {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}
impl RenderOnce for AppShell {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = ElementId::Name(self.id.clone());
        let key = |s: &'static str| ElementId::NamedChild(id.clone().into(), s.into());
        let state = w.use_keyed_state(key("state"), cx, |_, _| State::default());
        let narrow = w.viewport_size().width < px(768.);
        let collapsible = self.collapsible;
        // Navigation dismisses the narrow drawer; desktop collapse state survives breakpoint changes.
        if state.read(cx).selection != self.sidebar.selected || (!narrow && state.read(cx).drawer) {
            state.update(cx, |s, _| {
                s.selection = self.sidebar.selected.clone();
                s.drawer = false;
            });
        }
        let shown = !narrow && (!collapsible || !state.read(cx).hidden);
        let width = state.read(cx).width.unwrap_or(self.width).clamp(self.min, self.max);
        // Animate a fraction so resizing the open sidebar still tracks the pointer exactly.
        let fraction = base::transition(
            key("reveal"),
            if shown { 1.0_f32 } else { 0.0 },
            base::Transition::new(std::time::Duration::from_millis(160)).easing(base::Easing::CubicBezier {
                x1: 0.32,
                y1: 0.72,
                x2: 0.,
                y2: 1.,
            }),
            w,
            cx,
        );
        let reveal = if narrow || cx.reduce_motion() { if shown { 1. } else { 0. } } else { fraction };
        if self.shortcut && (collapsible || narrow) {
            let weak = state.downgrade();
            let window_id = w.window_handle().window_id();
            w.use_keyed_state(key("shortcut"), cx, move |_, cx| {
                App::observe_keystrokes(cx, move |event, window, cx| {
                    let m = &event.keystroke.modifiers;
                    if window.window_handle().window_id() == window_id
                        && event.keystroke.key == "b"
                        && (m.platform || m.control)
                        && !m.alt
                        && !m.shift
                    {
                        _ = weak.update(cx, |s, cx| {
                            s.toggle(window.viewport_size().width < px(768.), true);
                            cx.notify()
                        });
                    }
                })
            });
        }
        let c = colors(w, cx);
        let mut root = div().id(id.clone()).relative().size_full().min_w_0().min_h_0().flex().bg(c.layer[0]);
        self.content.inset_left = 1. - reveal;
        self.content.flat = self.flat;
        self.content.trigger = 1. - reveal;
        self.sidebar.inset = !self.flat && !narrow;
        self.sidebar.reserve_toggle = reveal > 0. && collapsible;
        if narrow {
            let handle = state.clone();
            root = root.child(
                Drawer::new(key("drawer"), cx)
                    .title("Navigation")
                    .flush()
                    .side(DrawerSide::Left)
                    .size(DrawerSize::Sm)
                    .open(state.read(cx).drawer)
                    .on_open_change(move |open, _, cx| {
                        handle.update(cx, |s, cx| {
                            s.drawer = *open;
                            cx.notify()
                        })
                    })
                    .child(self.sidebar.w_full()),
            );
        } else if reveal > 0. {
            if self.flat {
                self.sidebar = self.sidebar.bordered();
            }
            root = root.child(
                div()
                    .relative()
                    .flex_none()
                    .w(width * reveal)
                    .h_full()
                    .overflow_hidden()
                    .child(div().absolute().right_0().top_0().bottom_0().w(width).child(self.sidebar.w(width))),
            );
        }
        root = root.child(self.content);
        if collapsible || narrow {
            let handle = state.clone();
            let inset = px(if self.flat { 8. } else { 14. });
            root = root.child(
                Button::icon(key("toggle"), Icon::Sidebar, "Toggle sidebar")
                    .variant(Variant::Ghost)
                    .absolute()
                    .top(inset)
                    .left(inset + (width - px(40.) - inset) * reveal)
                    .on_click(move |_, _, cx| {
                        handle.update(cx, |s, cx| {
                            s.toggle(narrow, collapsible);
                            cx.notify()
                        })
                    }),
            );
        }
        if shown && self.resizable && reveal >= 1. {
            root = root.child(div().absolute().left(width).w_0().top_0().bottom_0().child(ResizeHandle::new(
                format!("{}-resize", self.id),
                width,
                self.min,
                self.max,
                move |size, _, cx| {
                    state.update(cx, |s, cx| {
                        s.width = Some(*size);
                        cx.notify()
                    })
                },
            )));
        }
        self.layout.apply(root)
    }
}
