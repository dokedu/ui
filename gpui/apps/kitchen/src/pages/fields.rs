//! Shorthand for the "In a field" sections of the form pages: the kit's `Field` with a label and an
//! optional description and error. An error marks the control invalid.

use dokedu_ui::prelude::*;
use gpui_kit::IntoElement;

pub fn field(
    label: &'static str,
    description: Option<&'static str>,
    error: Option<&'static str>,
    control: impl FieldControl + 'static,
) -> impl IntoElement {
    let mut field = Field::new().label(label);
    if let Some(description) = description {
        field = field.description(description);
    }
    if let Some(error) = error {
        field = field.error(error);
    }
    field.control(control)
}

/// `KITCHEN_OPEN=focus` starts a form page with its first control focused, for screenshots of the focus ring.
pub fn focus_on_open(handle: &gpui_kit::FocusHandle, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
    if std::env::var("KITCHEN_OPEN").as_deref() == Ok("focus") {
        window.focus(handle, cx);
    }
}
