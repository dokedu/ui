//! A slider: picks a number, or a range with two thumbs, by dragging along a track or with the arrow keys
//! (Home/End jump to the ends, Page Up/Down move ten steps). Dragging and clicking come from `gpui-base`'s
//! slider; the kit adds the look and keyboard control on each thumb.
//!
//! Create the state once (in the view's constructor) and subscribe to its `SliderEvent`s:
//!
//! ```ignore
//! let volume = cx.new(|_| SliderState::new().max(100.).default_value(40.));
//! cx.subscribe(&volume, |this, _, event: &SliderEvent, cx| ...).detach();
//! Slider::new("volume", &volume)
//! // A range: two thumbs
//! let budget = cx.new(|_| SliderState::new().step(5.).default_value((20., 80.)));
//! ```

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, ElementId, Entity, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, RenderOnce,
    SharedString, Styled, Window,
    base::{self, TestSupportExt as _},
    div,
    prelude::*,
    px, relative,
};

pub use gpui_kit::base::slider::{SliderEvent, SliderState, SliderValue};

use crate::components::control::{IndicatorState, dimmed, indicator};
use crate::components::field::FieldControl;
use crate::theme::colors;
use crate::tokens::Size;

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    state: Entity<SliderState>,
    size: Size,
    disabled: bool,
    invalid: bool,
    accessible_label: Option<SharedString>,
    layout: LayoutStyle,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, state: &Entity<SliderState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            size: Size::Md,
            disabled: false,
            invalid: false,
            accessible_label: None,
            layout: LayoutStyle::default(),
        }
    }
    /// `Md` (16px thumb) or `Sm` (14px thumb).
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
    /// A danger edge and halo on the thumbs. A `Field` with an error sets this.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    /// The name read to screen readers.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }
}

impl Layout for Slider {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl FieldControl for Slider {
    fn invalid(self, invalid: bool) -> Self {
        Slider::invalid(self, invalid)
    }
    fn field_label(mut self, label: SharedString) -> Self {
        self.accessible_label.get_or_insert(label);
        self
    }
}

/// `value` on the nearest step counted from `min`, inside the range.
fn snap(value: f32, min: f32, max: f32, step: f32) -> f32 {
    let value = if step > 0. && step.is_finite() { min + ((value - min) / step).round() * step } else { value };
    value.clamp(min, max)
}

/// Moves one thumb by keyboard and reports the change like a drag would (a change, then a release).
fn key_moves_thumb(state: &Entity<SliderState>, start: bool, key: &str, window: &mut Window, cx: &mut App) -> bool {
    state.update(cx, |s, cx| {
        let (min, max, step) = (s.min_value(), s.max_value(), s.step_value());
        let value = s.value();
        let current = if start { value.start() } else { value.end() };
        let target = match key {
            "right" | "up" => current + step,
            "left" | "down" => current - step,
            "pageup" => current + step * 10.,
            "pagedown" => current - step * 10.,
            "home" => min,
            "end" => max,
            _ => return false,
        };
        let next = snap(target, min, max, step);
        let new = match value {
            SliderValue::Single(_) => SliderValue::Single(next),
            SliderValue::Range(_, b) if start => SliderValue::Range(next.min(b), b),
            SliderValue::Range(a, _) => SliderValue::Range(a, next.max(a)),
        };
        if new != value {
            s.set_value(new, window, cx);
            cx.emit(SliderEvent::Change(new));
            cx.emit(SliderEvent::Release(new));
        }
        true
    })
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let (height, thumb) = match self.size {
            Size::Sm => (px(16.), px(14.)),
            _ => (px(20.), px(16.)),
        };
        let track_height = px(4.);
        let state = self.state.read(cx);
        let percentage = state.percentage();
        let is_range = state.value().is_range();
        let interactive = !self.disabled;

        let mut root = base::Slider::new(&self.state).disabled(self.disabled).relative().w_full().h(height);
        // Disabled parts fade one by one (see `dimmed`), so the thumbs stay opaque over the track
        let off = self.disabled;
        let (track_fill, range_fill) =
            if off { (dimmed(&c, c.neutral_fill[0]), dimmed(&c, c.primary)) } else { (c.neutral_fill[0], c.primary) };
        if let Some(label) = self.accessible_label.clone() {
            root = root.accessibility_label(label);
        }

        // The visible track spans the full width; the fill runs between the thumbs (from the start of the
        // track for a single value). It stops at the thumbs' edges rather than under them, so a dimmed
        // (disabled) thumb doesn't show the fill through it.
        let fill_left: gpui_kit::Length =
            if is_range { relative(percentage.start).into() } else { (-thumb / 2.).into() };
        let rail = div()
            .absolute()
            .left_0()
            .right_0()
            .top((height - track_height) / 2.)
            .h(track_height)
            .rounded_full()
            .overflow_hidden()
            .bg(track_fill)
            .child(
                div().absolute().top_0().bottom_0().left(thumb / 2.).right(thumb / 2.).child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(fill_left)
                        .right(relative(1. - percentage.end))
                        .when(is_range, |f| f.ml(thumb / 2.))
                        .mr(thumb / 2.)
                        .bg(range_fill),
                ),
            );

        // Thumbs stay inside the track: they travel the width minus their own. The indicator records the
        // geometry pointer positions map to, so it spans exactly that travel.
        let mut travel =
            base::SliderIndicator::new(&self.state).absolute().top_0().bottom_0().left(thumb / 2.).right(thumb / 2.);
        let thumbs: &[bool] = if is_range { &[true, false] } else { &[false] };
        for &start in thumbs {
            let at = if start { percentage.start } else { percentage.end };
            let part = if start { "thumb-start" } else { "thumb" };
            let thumb_id = ElementId::NamedChild(self.id.clone().into(), part.into());
            let focus = window
                .use_keyed_state(ElementId::NamedChild(thumb_id.clone().into(), "focus".into()), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();
            let group = SharedString::from(format!("slider-{}-{part}", self.id));
            let state = self.state.clone();
            let mut knob = indicator(
                &c,
                thumb,
                thumb / 2.,
                IndicatorState {
                    filled: false,
                    focused: show_ring,
                    invalid: self.invalid,
                    hover_group: interactive.then(|| group.clone()),
                    disabled: off,
                },
            )
            .group(group)
            .id(thumb_id)
            .test_support();
            if interactive {
                knob = knob.track_focus(&focus).on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if key_moves_thumb(&state, start, event.keystroke.key.as_str(), window, cx) {
                        cx.stop_propagation();
                    }
                });
            }
            travel = travel.child(
                base::SliderThumb::new(&self.state)
                    .start(start)
                    .disabled(self.disabled)
                    .absolute()
                    .top((height - thumb) / 2.)
                    .left(relative(at))
                    .ml(-thumb / 2.)
                    .size(thumb)
                    .child(knob),
            );
        }

        root = root.child(
            base::SliderTrack::new(&self.state).disabled(self.disabled).absolute().inset_0().child(rail).child(travel),
        );
        self.layout.apply(root)
    }
}
