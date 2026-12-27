//! A switch: an on/off toggle for settings that apply right away. With a label, clicking the text toggles
//! it too. Pressing stretches the thumb toward where it will go.
//!
//! ```ignore
//! Switch::new("archived")
//!     .label("Show archived workspaces")
//!     .checked(self.show_archived)
//!     .on_change(cx.listener(|this, on: &bool, _, cx| { this.show_archived = *on; cx.notify() }))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle, drop_shadow, halo};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled, Window,
    base, div, prelude::*, px,
};

use crate::components::control::{DISABLED_OPACITY, dimmed, faded, focus_handle, inline_label};
use crate::components::field::FieldControl;
use crate::theme::colors;
use crate::tokens::Size;

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    label: Option<SharedString>,
    accessible_label: Option<SharedString>,
    motion: Option<Rc<dyn Fn()>>,
    interaction: crate::Interaction,
    checked: bool,
    size: Size,
    disabled: bool,
    invalid: bool,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl Switch {
    /// Notify a host using its own display link only while another sample is needed.
    pub fn on_animation_frame(mut self, request: impl Fn() + 'static) -> Self {
        self.motion = Some(Rc::new(request));
        self
    }
    pub fn interaction(mut self, value: crate::Interaction) -> Self {
        self.interaction = value;
        self
    }
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            accessible_label: None,
            motion: None,
            interaction: Default::default(),
            checked: false,
            size: Size::Md,
            disabled: false,
            invalid: false,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    /// Text shown next to the switch. Clicking it toggles the switch.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// The name read to screen readers when there's no visible label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    /// `Md` (32×20) or `Sm` (26×16).
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Lg => Size::Md,
            Size::Inline => Size::Sm,
            other => other,
        };
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// A danger ring. A `Field` with an error sets this.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    /// Called with the next value.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for Switch {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl FieldControl for Switch {
    fn invalid(self, invalid: bool) -> Self {
        Switch::invalid(self, invalid)
    }
    fn label_action(&self) -> Option<super::field::LabelAction> {
        if self.disabled {
            return None;
        }
        let handler = self.on_change.clone()?;
        let next = !self.checked;
        let id = ElementId::NamedChild(self.id.clone().into(), "field-label".into());
        Some((id, Box::new(move |window, cx| handler(&next, window, cx))))
    }
    fn field_label(mut self, label: SharedString) -> Self {
        if self.accessible_label.is_none() && self.label.is_none() {
            self.accessible_label = Some(label);
        }
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let focus = focus_handle(&self.id, window, cx);
        let show_ring = self.interaction == crate::Interaction::Focus
            || (focus.is_focused(window) && window.last_input_was_keyboard());
        let group = SharedString::from(format!("switch-{}", self.id));
        let interactive = !self.disabled;
        let checked = self.checked;

        // Track and thumb sizes; the thumb travels the track's width minus its own and the 2px padding
        let (width, height, thumb) = match self.size {
            Size::Sm => (px(26.), px(16.), px(12.)),
            _ => (px(32.), px(20.), px(16.)),
        };
        let pad = px(2.);
        let travel = width - thumb - pad * 2.;
        let stretch = px(4.);
        let radius = height / 2.;

        // Off: a neutral fill that darkens on hover. On: the primary fill.
        let off = self.disabled;
        let hover = c.neutral_fill[1];
        let rest = if !off && matches!(self.interaction, crate::Interaction::Hover | crate::Interaction::Pressed) {
            hover
        } else {
            c.neutral_fill[0]
        };
        let thumb_fill = if off { dimmed(&c, c.layer[2]) } else { c.layer[2] };
        // Same tracking curve for press, release and reversal. The host can
        // change either target during a transition without resetting the thumb.
        let track_motion = |key: &'static str, target: f32, window: &mut Window, cx: &mut App| {
            let sample = base::transition_with_status(
                ElementId::NamedChild(self.id.clone().into(), key.into()),
                target,
                crate::Easing::OutExpo.transition(std::time::Duration::from_millis(150)),
                window,
                cx,
            );
            if matches!(sample.status, base::MotionStatus::Running | base::MotionStatus::Delayed)
                && let Some(request) = &self.motion
            {
                request();
            }
            sample.value
        };
        let pressed = !off && self.interaction == crate::Interaction::Pressed;
        let extra = stretch * track_motion("stretch", if pressed { 1. } else { 0. }, window, cx);
        let position = track_motion("position", if checked { 1. } else { 0. }, window, cx);
        let thumb_left = pad + (travel - extra) * position;
        let fill = if position <= 0. {
            rest
        } else if position >= 1. {
            c.primary
        } else {
            foundation::mix_oklch(rest, c.primary, position)
        };
        let fill = if off { dimmed(&c, fill) } else { fill };
        let thumb_el = div()
            .id("thumb")
            .absolute()
            .top(pad)
            .left(thumb_left)
            .h(thumb)
            .w(thumb + extra)
            .rounded_full()
            .bg(thumb_fill)
            .shadow(vec![
                drop_shadow(0.5, 1., faded(c.shadow_layer, off)),
                drop_shadow(1., 2., faded(c.shadow_layer, off)),
            ])
            .when(interactive, |t| {
                // While pressed the thumb stretches toward where it will go; when on, its right edge stays put
                t.group_active(group.clone(), move |s| {
                    let s = s.w(thumb + stretch);
                    if checked { s.left(thumb_left - stretch) } else { s }
                })
            });

        let track = div()
            .relative()
            .flex_none()
            .w(width)
            .h(height)
            .rounded_full()
            .bg(fill)
            .when(interactive && position <= 0., |t| t.group_hover(group.clone(), move |s| s.bg(hover)))
            .when(self.size == Size::Sm, |t| t.mt(px(2.)))
            .child(thumb_el)
            .when(show_ring && !self.invalid, |t| t.child(halo(radius, 2., 2., c.accent.solid)))
            .when(self.invalid, |t| t.child(halo(radius, 1., 2., faded(c.danger.ring, off))));

        let mut root = base::Switch::new(self.id.clone())
            .checked(checked)
            .disabled(self.disabled)
            .track_focus(&focus)
            .group(group)
            .flex()
            .items_start()
            .gap(px(8.))
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .text_color(c.fg_strong)
            .child(track);
        if let Some(label) = self.accessible_label.clone().or_else(|| self.label.clone()) {
            root = root.accessibility_label(label);
        }
        if let Some(label) = self.label {
            root = root.child(inline_label(label, None, &c).when(off, |l| l.opacity(DISABLED_OPACITY)));
        }
        if let Some(handler) = self.on_change {
            root = root.on_change(move |next, _, window, cx| handler(&next, window, cx));
        }
        self.layout.apply(root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{Context, Render, TestAppContext, size};
    use std::{cell::Cell, time::Duration};
    struct Demo(bool, Rc<Cell<bool>>);
    impl Render for Demo {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let signal = self.1.clone();
            signal.set(false);
            Switch::new("motion").checked(self.0).on_animation_frame(move || signal.set(true))
        }
    }
    #[test]
    fn native_motion_reverses_then_releases_the_display_link() {
        for step in [8, 16] {
            let mut cx = TestAppContext::single();
            cx.update(crate::init);
            let motion = Rc::new(Cell::new(false));
            let signal = motion.clone();
            let handle = cx.open_window(size(px(120.), px(50.)), move |_, _| Demo(false, signal));
            cx.run_until_parked();
            assert!(!motion.get());
            let frame = |cx: &mut TestAppContext, value: bool, ms| {
                cx.executor().advance_clock(Duration::from_millis(ms));
                handle
                    .update(cx, |v, _, cx| {
                        v.0 = value;
                        cx.notify();
                    })
                    .unwrap();
                cx.run_until_parked();
                motion.get()
            };
            assert!(frame(&mut cx, true, 0));
            assert!(frame(&mut cx, true, step));
            assert!(frame(&mut cx, false, step));
            assert!(!frame(&mut cx, false, 180));
            cx.update(|cx| cx.set_reduce_motion(true));
            assert!(!frame(&mut cx, true, step));
            handle.update(&mut cx, |_, w, _| w.remove_window()).unwrap();
            cx.quit();
        }
    }
}
