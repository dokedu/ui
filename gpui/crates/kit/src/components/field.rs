//! A field: a label, a description and an error message around one control (an input, checkbox, radio
//! group, switch or slider). Passing an error marks the control invalid; a control without a visible label
//! of its own is announced with the field's label.
//!
//! ```ignore
//! Field::new()
//!     .label("Email")
//!     .description("We never share it")
//!     .error("Enter a valid email address")
//!     .control(Input::new(&self.email))
//! ```

use gpui_kit::{AnyElement, App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled, Window, div, px};
use strata::{Layout, LayoutStyle};

use crate::components::input::Input;
use crate::components::wrapped_text::WrappedText;
use crate::theme::colors;
use crate::tokens::TextSize;

/// A control a `Field` can wrap: it can show an invalid state and take the field's label as its accessible
/// name.
pub trait FieldControl: IntoElement + Sized {
    fn invalid(self, invalid: bool) -> Self;
    /// Called with the field's label. Controls without a visible label use it as their accessible name.
    fn field_label(self, _label: SharedString) -> Self {
        self
    }
}

impl FieldControl for Input {
    fn invalid(self, invalid: bool) -> Self {
        Input::invalid(self, invalid)
    }
}

type ControlBuilder = Box<dyn FnOnce(bool, Option<SharedString>) -> AnyElement>;

#[derive(IntoElement)]
pub struct Field {
    label: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    control: Option<ControlBuilder>,
    layout: LayoutStyle,
}

impl Field {
    pub fn new() -> Self {
        Self { label: None, description: None, error: None, control: None, layout: LayoutStyle::default() }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// A hint under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// An error under the control. Marks the control invalid.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }
    /// The control this field describes.
    pub fn control(mut self, control: impl FieldControl + 'static) -> Self {
        self.control = Some(Box::new(move |invalid, label| {
            let control = control.invalid(invalid);
            let control = match label {
                Some(label) => control.field_label(label),
                None => control,
            };
            control.into_any_element()
        }));
        self
    }
}

impl Default for Field {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for Field {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let mut root = div().flex().flex_col().w_full().min_w_0().gap(px(6.));
        if self.label.is_some() || self.description.is_some() {
            let mut heading = div().flex().flex_col().gap(px(2.));
            if let Some(label) = self.label.clone() {
                heading = heading.child(
                    TextSize::Sm.apply(div()).w_full().min_w_0().truncate().text_color(c.fg_strong).child(label),
                );
            }
            if let Some(description) = self.description {
                heading = heading
                    .child(TextSize::Xs.apply(div()).text_color(c.fg_subtle).child(WrappedText::new(description)));
            }
            root = root.child(heading);
        }
        if let Some(control) = self.control {
            root = root.child(control(self.error.is_some(), self.label));
        }
        if let Some(error) = self.error {
            root = root.child(TextSize::Xs.apply(div()).text_color(c.danger.text).child(WrappedText::new(error)));
        }
        self.layout.apply(root)
    }
}

macro_rules! invalid_only_field_controls {
    ($($ty:ty),* $(,)?) => {
        $(
            impl FieldControl for $ty {
                fn invalid(self, invalid: bool) -> Self {
                    <$ty>::invalid(self, invalid)
                }
            }
        )*
    };
}

invalid_only_field_controls!(
    crate::components::textarea::Textarea,
    crate::components::number_field::NumberField,
    crate::components::pin_input::PinInput,
    crate::components::secret_input::SecretInput,
    crate::components::tags_input::TagsInput,
    crate::components::select::Select,
    crate::components::combobox::Combobox,
);
