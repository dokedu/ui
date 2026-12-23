//! A menu of actions on right-click or long press over an area. Its items are the same `MenuItem`s as a `Dropdown`'s.
//!
//! The menu opens at the pointer, snapped inside the window, takes focus, and closes on Escape, an outside
//! click or a selection, handing focus back. Up and Down move between items, Enter or Space selects.
//!
//! It opens by itself; `open(true)` opens it in the middle of the area, and `on_open_change` reports
//! right-clicks and dismissals, for controlling it.
//!
//! ```ignore
//! ContextMenu::new("file-menu", Surface::layer(Layer::L1).dashed().child(Text::new("Right-click here")))
//!     .label("File")
//!     .item(MenuItem::new("rename", "Rename").leading(Icon::Settings).on_select(|_, _| ...))
//!     .separator()
//!     .item(MenuItem::new("delete", "Delete").tone(Tone::Danger))
//! ```

use std::rc::Rc;
use std::time::Duration;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    Anchor, AnyElement, App, Bounds, Context, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    MouseButton, MouseDownEvent, ParentElement as _, Pixels, Point, Render, RenderOnce, SharedString, Styled as _,
    Task, Window, anchored, base, deferred, div,
};

use gpui_kit::base::{ElementExt as _, TestSupportExt as _};

use crate::components::menu::{Dismiss, Entry, MenuItem, menu_panel};
use crate::components::overlay::{POP_IN, POP_OUT, presence};
use crate::theme::colors;

#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    trigger: AnyElement,
    entries: Vec<Entry>,
    disabled: bool,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
    layout: LayoutStyle,
}

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

impl ContextMenu {
    /// `trigger` is the area that opens the menu on right-click.
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            entries: Vec::new(),
            disabled: false,
            open: None,
            on_open_change: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }
    /// A small heading for the items below it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Label(label.into()));
        self
    }
    /// Right-clicking the area does nothing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Opens the menu in the middle of the area, or closes it.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }
    /// Called with `true` for a right-click and `false` for Escape, an outside click or a selection.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for ContextMenu {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

/// Where the menu is open, and the focus to hand back when it closes.
struct MenuState {
    open: bool,
    position: Point<Pixels>,
    /// The area's bounds in the last frame, for opening in its middle.
    bounds: Option<Bounds<Pixels>>,
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    pending: Option<Task<()>>,
    on_open_change: Option<OpenChange>,
}

impl MenuState {
    fn show(&mut self, position: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        self.pending = None;
        if !self.open {
            self.previous = window.focused(cx);
        }
        let opening = !self.open;
        self.open = true;
        self.position = position;
        window.focus(&self.focus, cx);
        cx.notify();
        if opening && let Some(handler) = self.on_open_change.clone() {
            handler(&true, window, cx);
        }
    }

    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        self.open = false;
        if self.focus.contains_focused(window, cx) {
            match self.previous.take() {
                Some(previous) => window.focus(&previous, cx),
                None => window.blur(cx),
            }
        }
        cx.notify();
        if let Some(handler) = self.on_open_change.clone() {
            handler(&false, window, cx);
        }
    }
}

impl Render for MenuState {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let state =
            window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "state".into()), cx, |_, cx| {
                MenuState {
                    open: false,
                    position: Point::default(),
                    bounds: None,
                    focus: cx.focus_handle(),
                    previous: None,
                    pending: None,
                    on_open_change: None,
                }
            });
        let wanted = self.open;
        let focus_now = state.update(cx, |s, _| {
            s.on_open_change = self.on_open_change;
            if self.disabled {
                s.pending = None;
            }
            match wanted {
                Some(true) if !s.open => s.bounds.map(|bounds| {
                    s.open = true;
                    s.position = bounds.center();
                    s.focus.clone()
                }),
                Some(false) if s.open => {
                    s.open = false;
                    None
                }
                _ => None,
            }
        });
        if let Some(focus) = focus_now {
            window.defer(cx, move |window, cx| window.focus(&focus, cx));
        }
        let (open, position, focus) = {
            let s = state.read(cx);
            (s.open && !self.disabled, s.position, s.focus.clone())
        };

        let bounds_state = state.downgrade();
        let mut area =
            div().id(self.id.clone()).test_support().child(self.trigger).on_prepaint(move |bounds, window, cx| {
                _ = bounds_state.update(cx, |s, _| {
                    let first = s.bounds.is_none();
                    s.bounds = Some(bounds);
                    // A menu asked to open before the area was measured opens on the next frame
                    if first && wanted == Some(true) {
                        window.refresh();
                    }
                });
            });
        if !self.disabled {
            area = area
                .on_mouse_down(
                    MouseButton::Left,
                    window.listener_for(&state, |state, event: &MouseDownEvent, window, cx| {
                        let position = event.position;
                        state.pending = Some(cx.spawn_in(window, async move |this, cx| {
                            cx.background_executor().timer(Duration::from_millis(700)).await;
                            _ = this.update_in(cx, |state, window, cx| state.show(position, window, cx));
                        }));
                    }),
                )
                .on_mouse_move(window.listener_for(&state, |state, _, _, _| state.pending = None))
                .on_mouse_up(MouseButton::Left, window.listener_for(&state, |state, _, _, _| state.pending = None))
                .on_mouse_up_out(MouseButton::Left, window.listener_for(&state, |state, _, _, _| state.pending = None))
                .on_mouse_down(
                    MouseButton::Right,
                    window.listener_for(&state, |state, event: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        state.show(event.position, window, cx);
                    }),
                );
        }
        // Pops in and out like Dokedu's menus (a fade; GPUI can't scale)
        let shown =
            presence(ElementId::NamedChild(self.id.clone().into(), "motion".into()), open, POP_IN, POP_OUT, window, cx);
        if let Some(opacity) = shown {
            let dismiss_state = state.downgrade();
            let dismiss: Dismiss = Rc::new(move |window, cx| {
                _ = dismiss_state.update(cx, |state, cx| state.dismiss(window, cx));
            });
            let outside = dismiss.clone();
            let menu = menu_panel(
                ElementId::NamedChild(self.id.into(), "menu".into()),
                self.entries,
                &focus,
                dismiss,
                &c,
                window,
                cx,
            )
            .occlude()
            .opacity(opacity)
            .on_mouse_down_out(move |_, window, cx| outside(window, cx));
            // Opens down and to the right of the pointer, flipping up or left where the window ends
            area = area.child(
                deferred(anchored().anchor(Anchor::TopLeft).position(position).child(menu))
                    .with_priority(base::POPUP_PRIORITY),
            );
        }
        self.layout.apply(area)
    }
}
