//! A number input with minus and plus steppers, looking like `Input`. Like Dokedu's (Reka's) number field:
//! Up and Down step it, Page Up and Page Down step by ten, Home and End jump to the limits, and the
//! steppers dim at the limits. Stepping, clamping on blur and number-only editing come from
//! `gpui-base`'s NumberInput.
//!
//! A `NumberFormat` shows the value as currency or a percentage while the field isn't being edited; the
//! state always holds the plain number.
//!
//! ```ignore
//! let seats = cx.new(|cx| InputState::new(window, cx).default_value("5"));
//! NumberField::new(&seats).min(1.).max(10.)
//! // 12.5 shows as "12,50 €"
//! NumberField::new(&price).format(NumberFormat::currency("€").locale(NumberLocale::De))
//! // Read it back with `seats.read(cx).value()`, or subscribe to `InputEvent::Change`.
//! ```

use crate::typography::BodyText as _;
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, Entity, Focusable as _, Global, InteractiveElement as _, IntoElement, KeyBinding, KeyContext, MouseButton,
    ParentElement as _, RenderOnce, SharedString, Styled, TextAlign, Window,
    base::{
        self, StepAction, TestSupportExt as _,
        input::{Input as BaseInput, InputState},
    },
    div,
    prelude::*,
    px,
};

use crate::components::field_frame::{FieldState, blur_on_outside, editor_style, field_frame, field_size, small_icon};
use crate::theme::colors;
use crate::tokens::{Radius, Size};

gpui_kit::actions!(kit_number_field, [PageUp, PageDown, ToMin, ToMax]);

const CONTEXT: &str = "KitNumberField";

/// The key bindings, registered the first time a number field renders. They bind to the editor inside a
/// number field, and being registered after the editor's own Home, End and Page keys, they win there.
struct KeysBound;

impl Global for KeysBound {}

fn bind_keys(cx: &mut App) {
    if cx.has_global::<KeysBound>() {
        return;
    }
    cx.set_global(KeysBound);
    let inside = format!("{CONTEXT} > Input");
    cx.bind_keys([
        KeyBinding::new("pageup", PageUp, Some(&inside)),
        KeyBinding::new("pagedown", PageDown, Some(&inside)),
        // Home and End only jump when there's a limit to jump to; otherwise they move the caret
        KeyBinding::new("home", ToMin, Some(&format!("({CONTEXT} && has_min) > Input"))),
        KeyBinding::new("end", ToMax, Some(&format!("({CONTEXT} && has_max) > Input"))),
    ]);
}

/// The conventions a formatted number follows: decimal and group separators, where a symbol goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberLocale {
    /// `€1,234.50`, `25%`
    #[default]
    En,
    /// `1.234,50 €`, `25 %`
    De,
}

#[derive(Clone, Debug, PartialEq)]
enum NumberStyle {
    Decimal,
    Currency(SharedString),
    Percent,
}

/// How a `NumberField` shows its value when it isn't being edited, like `Intl.NumberFormat` options.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberFormat {
    style: NumberStyle,
    locale: NumberLocale,
    fraction_digits: Option<usize>,
}

impl NumberFormat {
    /// Plain numbers with group separators.
    pub fn decimal() -> Self {
        Self { style: NumberStyle::Decimal, locale: NumberLocale::En, fraction_digits: None }
    }
    /// Money in the given currency symbol, with two decimals: `€12.50`.
    pub fn currency(symbol: impl Into<SharedString>) -> Self {
        Self { style: NumberStyle::Currency(symbol.into()), locale: NumberLocale::En, fraction_digits: Some(2) }
    }
    /// A fraction shown as a percentage: 0.25 is `25%`. Whole percents unless `fraction_digits` says otherwise.
    pub fn percent() -> Self {
        Self { style: NumberStyle::Percent, locale: NumberLocale::En, fraction_digits: Some(0) }
    }
    pub fn locale(mut self, locale: NumberLocale) -> Self {
        self.locale = locale;
        self
    }
    /// Exactly this many decimals.
    pub fn fraction_digits(mut self, digits: usize) -> Self {
        self.fraction_digits = Some(digits);
        self
    }

    /// The value as this format shows it.
    pub fn format(&self, value: f64) -> String {
        let shown = if self.style == NumberStyle::Percent { value * 100. } else { value };
        let digits = match self.fraction_digits {
            Some(digits) => format!("{:.*}", digits, shown.abs()),
            // Up to three decimals without trailing zeros, like Intl's default
            None => {
                let text = format!("{:.3}", shown.abs());
                text.trim_end_matches('0').trim_end_matches('.').to_string()
            }
        };
        let (int, fraction) = digits.split_once('.').unwrap_or((&digits, ""));
        let (group, decimal) = match self.locale {
            NumberLocale::En => (',', '.'),
            NumberLocale::De => ('.', ','),
        };
        let mut number = String::new();
        for (ix, ch) in int.chars().enumerate() {
            if ix > 0 && (int.len() - ix) % 3 == 0 {
                number.push(group);
            }
            number.push(ch);
        }
        if !fraction.is_empty() {
            number.push(decimal);
            number.push_str(fraction);
        }
        let sign = if shown < 0. && digits.chars().any(|c| c.is_ascii_digit() && c != '0') { "-" } else { "" };
        // German puts a (non-breaking) space before the symbol
        match (&self.style, self.locale) {
            (NumberStyle::Decimal, _) => format!("{sign}{number}"),
            (NumberStyle::Currency(symbol), NumberLocale::En) => format!("{sign}{symbol}{number}"),
            (NumberStyle::Currency(symbol), NumberLocale::De) => format!("{sign}{number}\u{a0}{symbol}"),
            (NumberStyle::Percent, NumberLocale::En) => format!("{sign}{number}%"),
            (NumberStyle::Percent, NumberLocale::De) => format!("{sign}{number}\u{a0}%"),
        }
    }
}

#[derive(IntoElement)]
pub struct NumberField {
    state: Entity<InputState>,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    format: Option<NumberFormat>,
    label: Option<SharedString>,
    size: Size,
    invalid: bool,
    disabled: bool,
    layout: LayoutStyle,
}

impl NumberField {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            min: None,
            max: None,
            step: 1.,
            format: None,
            label: None,
            size: Size::Md,
            invalid: false,
            disabled: false,
            layout: LayoutStyle::default(),
        }
    }
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }
    /// How far a stepper or arrow key moves the value. 1 by default; Page Up and Down move ten steps.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }
    /// Shows the value formatted (currency, percent) while the field isn't focused.
    pub fn format(mut self, format: NumberFormat) -> Self {
        self.format = Some(format);
        self
    }
    /// The name read to screen readers; the field shows no label of its own.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// `Md` or `Sm`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = field_size(size);
        self
    }
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

super::field::editor_field_control!(NumberField);

impl Layout for NumberField {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

/// Moves the value `steps` steps in a direction, stopping at the limits. An empty field starts from the
/// lower limit (or 0).
fn step_by(
    state: &mut InputState,
    action: StepAction,
    step: f64,
    limits: (Option<f64>, Option<f64>),
) -> Option<String> {
    let (min, max) = limits;
    let value = state.value();
    let current = value.trim().parse::<f64>().ok();
    let at_min = matches!((current, min), (Some(v), Some(m)) if v <= m);
    let at_max = matches!((current, max), (Some(v), Some(m)) if v >= m);
    if (action == StepAction::Decrement && at_min) || (action == StepAction::Increment && at_max) {
        return None;
    }
    base::step_value(&value, action, step, min, max)
        .or_else(|| current.is_none().then(|| fmt_number(min.unwrap_or(0.))))
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        bind_keys(cx);
        let c = colors(window, cx);
        let disabled = self.disabled;
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let (min, max, step) = (self.min, self.max, self.step);
        self.state.update(cx, |state, cx| {
            state.set_editor_style(editor_style(&c));
            state.set_min(min, window, cx);
            state.set_max(max, window, cx);
            state.set_step(Some(base::NumberStep::from(step)), window, cx);
            if state.presentation().text_align() != TextAlign::Center {
                state.set_text_align(TextAlign::Center, cx);
            }
            // Read-only rather than the base's disabled, which would dim the text a second time under the
            // frame's opacity
            if state.presentation().is_readonly() != disabled {
                state.set_readonly(disabled, cx);
            }
        });
        let value = self.state.read(cx).value().trim().parse::<f64>().ok();
        let at_min = matches!((value, min), (Some(v), Some(m)) if v <= m);
        let at_max = matches!((value, max), (Some(v), Some(m)) if v >= m);
        // Formatted text stands in for the editor until the field is focused
        let formatted = match (&self.format, value) {
            (Some(format), Some(value)) if !focused => Some(format.format(value)),
            _ => None,
        };

        // Dokedu's stepper icons are 14px in both sizes
        let (height, gap, side) = match self.size {
            Size::Sm => (px(28.), px(2.), px(20.)),
            _ => (px(32.), px(4.), px(24.)),
        };
        let (hover, active, idle, strong) = (c.tint, c.tint_strong, c.fg_subtle, c.fg_strong);
        let stepper = move |b: base::Button, icon: &'static str, dimmed: bool| {
            b.size(side)
                .flex()
                .items_center()
                .justify_center()
                .rounded(Radius::Md.px())
                .text_color(idle)
                // The whole field dims when disabled, so a limit doesn't dim its stepper twice
                .when(dimmed && !disabled, |b| b.opacity(0.4))
                .when(!dimmed && !disabled, |b| {
                    b.hover(move |s| s.bg(hover).text_color(strong)).active(move |s| s.bg(active))
                })
                .child(small_icon(icon, 14., idle))
        };

        let id = self.state.entity_id();
        let state = self.state.clone();
        let stepping = |steps: f64| {
            let state = self.state.clone();
            move |action: StepAction, window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.focus(window, cx);
                    if let Some(next) = step_by(state, action, step * steps, (min, max)) {
                        state.set_value(next, window, cx);
                    }
                });
            }
        };
        let on_step = stepping(1.);
        let (page_up, page_down) = (stepping(10.), stepping(10.));
        let jump = |limit: Option<f64>| {
            let state = self.state.clone();
            move |window: &mut Window, cx: &mut App| {
                if let Some(limit) = limit {
                    state.update(cx, |state, cx| state.set_value(fmt_number(limit), window, cx));
                }
            }
        };
        let (to_min, to_max) = (jump(min), jump(max));

        let input = match formatted {
            Some(text) => div().size_full().flex().items_center().justify_center().child(text).into_any_element(),
            None => BaseInput::new(&self.state).into_any_element(),
        };
        let mut field = base::NumberInput::new(&self.state)
            .disabled(disabled)
            .h(height)
            .w_full()
            .min_w_0()
            .px(px(4.))
            .body_text(crate::typography(cx))
            .decrement_button(move |b| stepper(b, "icons/minus.svg", at_min))
            .increment_button(move |b| stepper(b, "icons/plus.svg", at_max))
            .input(div().size_full().px(gap).child(input))
            .on_step(on_step);
        if let Some(label) = self.label {
            field = field.accessibility_label(label);
        }
        let mut context = KeyContext::default();
        context.add(CONTEXT);
        if min.is_some() {
            context.add("has_min");
        }
        if max.is_some() {
            context.add("has_max");
        }
        let frame = div()
            .id(("number-field", id))
            .test_support()
            .key_context(context)
            .flex()
            .w_full()
            .min_w_0()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !disabled {
                    state.update(cx, |state, cx| state.focus(window, cx));
                }
            })
            .when(!disabled, |frame| {
                frame
                    .on_action(move |_: &PageUp, window, cx| page_up(StepAction::Increment, window, cx))
                    .on_action(move |_: &PageDown, window, cx| page_down(StepAction::Decrement, window, cx))
                    .on_action(move |_: &ToMin, window, cx| to_min(window, cx))
                    .on_action(move |_: &ToMax, window, cx| to_max(window, cx))
            })
            .child(field);
        let frame = field_frame(
            frame,
            &c,
            SharedString::from(format!("number-field-{id}")),
            Radius::Lg.px(),
            FieldState { active: focused, invalid: self.invalid, disabled },
        );
        self.layout.apply(blur_on_outside(frame, &self.state.read(cx).focus_handle(cx), window))
    }
}

fn fmt_number(value: f64) -> String {
    if value.fract() == 0. { format!("{value:.0}") } else { value.to_string() }
}
