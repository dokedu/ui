use super::{Button, DateState, Variant, wrapped_text::label};
use crate::{
    theme::colors,
    tokens::{Radius, Size, TextSize},
};
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, Entity, FocusHandle, FontFeatures, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window, base::TestSupportExt as _, div,
    prelude::FluentBuilder as _, px,
};

use super::{
    Calendar, FieldControl, Icon, Popover, SideAlign, TimeGranularity,
    field_frame::{FieldState, blur_on_outside, field_frame, field_size},
};

/// Segmented date, date range, time or combined date-time editor, determined by its state.
/// A picker uses the same entity for its popup and inline segments.
#[derive(IntoElement)]
pub struct DateField {
    id: SharedString,
    state: Entity<DateState>,
    size: Size,
    disabled: bool,
    invalid: bool,
    picker: bool,
    popup: bool,
    name: Option<SharedString>,
    layout: LayoutStyle,
}
impl DateField {
    pub fn new(id: impl Into<SharedString>, state: &Entity<DateState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            size: Size::Md,
            disabled: false,
            invalid: false,
            picker: false,
            popup: false,
            name: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn picker(mut self) -> Self {
        self.picker = true;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn size(mut self, size: Size) -> Self {
        self.size = field_size(size);
        self
    }
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}
impl FieldControl for DateField {
    fn invalid(self, invalid: bool) -> Self {
        self.invalid(invalid)
    }
    fn field_label(mut self, label: SharedString) -> Self {
        self.name = Some(label);
        self
    }
}
impl Layout for DateField {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}
impl RenderOnce for DateField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let s = *self.state.read(cx);
        let popup = self.popup;
        let picker = self.picker && !s.time_only;
        let small = self.size == Size::Sm;
        let pad = if small { 6. } else { 8. };
        let id = |name: &str| SharedString::from(format!("{}-{name}", self.id));
        let handle = |key: SharedString, window: &mut Window, cx: &mut App| {
            window.use_keyed_state(key, cx, |_, cx| cx.focus_handle()).read(cx).clone().tab_stop(!self.disabled)
        };
        let mut order = Vec::new();
        if !popup && !s.time_only {
            for base in [0, 3].into_iter().take(if s.range { 2 } else { 1 }) {
                order.extend(if s.german { [base + 1, base, base + 2] } else { [base, base + 1, base + 2] });
            }
        }
        if s.clock {
            order.push(6);
            if s.precision != TimeGranularity::Hour {
                order.push(7)
            }
            if s.precision == TimeGranularity::Second {
                order.push(8)
            }
            if !s.hour24 {
                order.push(9)
            }
        }

        let handles: Vec<FocusHandle> = order.iter().map(|p| handle(id(&format!("focus-{p}")), window, cx)).collect();
        let trigger_focus = picker.then(|| handle(id("trigger-focus"), window, cx));
        let active = handles.iter().chain(trigger_focus.iter()).any(|h| h.is_focused(window));
        let mut segments = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .overflow_hidden()
            .whitespace_nowrap()
            .font_features(FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])));
        for (pos, &part) in order.iter().enumerate() {
            let value = s.parts[part];
            let display = match (part, value) {
                (9, Some(1)) => "PM".into(),
                (9, _) => "AM".into(),
                (6, Some(h)) if !s.hour24 => ((h + 11) % 12 + 1).to_string(),
                (0..=5, Some(v)) => v.to_string(),
                (_, Some(v)) => format!("{v:02}"),
                (0 | 3, None) => "mm".into(),
                (1 | 4, None) => if s.german { "tt" } else { "dd" }.into(),
                (2 | 5, None) => if s.german { "jjjj" } else { "yyyy" }.into(),
                _ => "––".into(),
            };

            if pos > 0 {
                let literal = match part {
                    6 => ", ",
                    7 | 8 => ":",
                    9 => " ",
                    _ if pos == 3 => "–",
                    _ if s.german => ".",
                    _ => "/",
                };
                segments = segments.child(
                    div()
                        .flex_none()
                        .text_color(c.fg_weak)
                        .when(pos == 3 && part < 6, |d| d.px(px(6.)))
                        .child(label(literal.into(), false)),
                );
            }
            let name =
                ["Month", "Day", "Year", "End month", "End day", "End year", "Hour", "Minute", "Second", "Day period"]
                    [part];
            let title = if let Some(field) = &self.name {
                format!("{field}, {name}: {display}")
            } else {
                format!("{name}: {display}")
            };
            let mut segment = div()
                .id(id(&format!("segment-{part}")))
                .test_support()
                .role(gpui_kit::Role::SpinButton)
                .aria_label(title)
                .px(px(2.))
                .flex_none()
                .rounded(Radius::Sm.px())
                .text_color(if value.is_some() { c.fg_strong } else { c.fg_weak })
                .child(label(display.into(), false));
            if !self.disabled {
                let focus = handles[pos].clone();
                let prev = pos.checked_sub(1).map(|p| handles[p].clone());
                let next = handles.get(pos + 1).cloned();
                let state = self.state.clone();
                let clicked = state.clone();
                segment = segment
                    .track_focus(&focus)
                    .when(focus.is_focused(window), |d| d.bg(c.tint))
                    .on_click(move |_, window, cx| {
                        clicked.update(cx, |s, cx| {
                            s.finish(popup);
                            cx.notify();
                        });
                        focus.focus(window, cx);
                        window.refresh();
                    })
                    .on_key_down(move |e, window, cx| {
                        let key = e.keystroke.key.as_str();
                        if e.keystroke.modifiers.platform || e.keystroke.modifiers.control {
                            return;
                        }
                        state.update(cx, |s, cx| {
                            let target = match key {
                                "left" => prev.as_ref(),
                                "right" | "/" | "." | ":" | "," => next.as_ref(),
                                "tab" => {
                                    s.finish(popup);
                                    cx.notify();
                                    window.refresh();
                                    return;
                                }
                                _ => match s.change(part, key, popup) {
                                    Some(true) => next.as_ref(),
                                    Some(false) => None,
                                    None => return,
                                },
                            };
                            if let Some(target) = target {
                                s.finish(popup);
                                target.focus(window, cx);
                            }
                            cx.stop_propagation();
                            cx.notify();
                            window.refresh();
                        });
                    });
            }
            segments = segments.child(segment);
        }
        let status = FieldState { active, invalid: !popup && (self.invalid || s.invalid()), disabled: self.disabled };
        let mut root = field_frame(
            TextSize::Sm
                .apply(div(), cx)
                .id(self.id.clone())
                .test_support()
                .flex()
                .items_center()
                .w_full()
                .min_w_0()
                .h(px(if small { 28. } else { 32. }))
                .pl(px(pad))
                .pr(px(if picker { pad - 4. } else { pad })),
            &c,
            id("frame"),
            Radius::Lg.px(),
            status,
        )
        .child(segments);
        if let Some(focus) = handles.iter().find(|h| h.is_focused(window)) {
            root = blur_on_outside(root, focus, window);
        }
        if let Some(trigger_focus) = trigger_focus {
            let trigger = Button::icon(id("open"), Icon::Calendar, "Open calendar")
                .variant(Variant::Ghost)
                .size(Size::Inline)
                .focus_handle(&trigger_focus)
                .disabled(self.disabled);
            let focus = handle(id("grid-focus"), window, cx);
            let state = self.state.clone();
            let mut popover = Popover::new(id("popover"), trigger)
                .open(s.open && !self.disabled)
                .align(SideAlign::End)
                .initial_focus(focus.clone())
                .on_open_change(move |open, window, cx| {
                    state.update(cx, |s, cx| {
                        s.finish(false);
                        s.set_open(*open);
                        cx.notify();
                    });
                    window.refresh();
                })
                .child(Calendar::new(id("calendar"), &self.state).focus(focus));
            if s.clock {
                let mut time = Self::new(id("time"), &self.state).size(Size::Sm).w(px(144.));
                time.popup = true;
                popover = popover.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .pt(px(12.))
                        .border_t_1()
                        .border_color(c.border_subtle)
                        .child(div().text_color(c.fg_subtle).child(label("Time".into(), false)))
                        .child(time),
                );
            }
            root = root.child(popover);
        }
        self.layout.apply(root)
    }
}
