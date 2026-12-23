//! Hover intent for tooltips and hover cards: open after the pointer rests on a trigger, close a little after
//! it leaves both the trigger and the floating panel.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{App, Context, FocusHandle, IntoElement, Render, Task, Window, div};

pub(crate) type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

pub(crate) struct HoverIntent {
    pub open: bool,
    pub focus: FocusHandle,
    trigger: bool,
    panel: bool,
    open_delay: Duration,
    close_delay: Duration,
    on_open_change: Option<OpenChange>,
    pending: Option<Task<()>>,
}

impl HoverIntent {
    pub fn new(cx: &mut App) -> Self {
        Self {
            open: false,
            focus: cx.focus_handle(),
            trigger: false,
            panel: false,
            open_delay: Duration::ZERO,
            close_delay: Duration::ZERO,
            on_open_change: None,
            pending: None,
        }
    }

    /// Takes this render's props. Timers outlive the element that set them, so the handler lives here.
    pub fn sync(&mut self, open_delay: Duration, close_delay: Duration, on_open_change: Option<OpenChange>) {
        self.open_delay = open_delay;
        self.close_delay = close_delay;
        self.on_open_change = on_open_change;
    }

    pub fn hover_trigger(&mut self, hovered: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.trigger = hovered;
        self.schedule(window, cx);
    }

    pub fn hover_panel(&mut self, hovered: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.panel = hovered;
        self.schedule(window, cx);
    }

    fn schedule(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let want = self.trigger || self.panel;
        if want == self.open {
            self.pending = None;
            return;
        }
        let delay = if want { self.open_delay } else { self.close_delay };
        if delay.is_zero() {
            self.pending = None;
            self.set_open(want, window, cx);
            return;
        }
        self.pending = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(delay).await;
            _ = this.update_in(cx, |this, window, cx| {
                this.pending = None;
                if (this.trigger || this.panel) == want {
                    this.set_open(want, window, cx);
                }
            });
        }));
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open == open {
            return;
        }
        self.open = open;
        cx.notify();
        if let Some(handler) = self.on_open_change.clone() {
            handler(&open, window, cx);
        }
    }
}

impl Render for HoverIntent {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
