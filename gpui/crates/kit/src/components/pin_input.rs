//! One box per character for short codes (sign-in, verification). Typing fills the boxes left to right,
//! Backspace empties the last one, and pasting a code fills them all. Boxes take digits unless the input
//! is `PinInputType::Text`. Key handling comes from `gpui-base`'s OTP input; the kit draws the boxes and
//! adds paste and text codes.
//!
//! ```ignore
//! let code = cx.new(|cx| PinInputState::new(6, window, cx));
//! PinInput::new(&code)
//! // `code.read(cx).value()` is the joined code; subscribe to `PinInputEvent::Complete` to submit it.
//! ```

use crate::typography::BodyText as _;
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, Entity, Focusable as _, InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, ParentElement as _,
    RenderOnce, SharedString, Styled, Window,
    base::{self, TestSupportExt as _},
    div, px,
};

pub use gpui_kit::base::{OtpEvent as PinInputEvent, OtpState as PinInputState};

use crate::components::field_frame::{FieldState, blur_on_outside, field_frame, field_size};
use crate::theme::colors;
use crate::tokens::{Radius, Size};

/// What the boxes accept, like Dokedu's `type`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PinInputType {
    /// Digits only.
    #[default]
    Number,
    /// Any character but whitespace, for codes like invite codes.
    Text,
}

impl PinInputType {
    fn accepts(self, ch: char) -> bool {
        match self {
            PinInputType::Number => ch.is_ascii_digit(),
            PinInputType::Text => !ch.is_whitespace() && !ch.is_control(),
        }
    }
}

#[derive(IntoElement)]
pub struct PinInput {
    state: Entity<PinInputState>,
    input_type: PinInputType,
    placeholder: Option<SharedString>,
    size: Size,
    invalid: bool,
    disabled: bool,
    layout: LayoutStyle,
}

impl PinInput {
    /// The number of boxes comes from the state: `PinInputState::new(6, window, cx)`. Mask the digits
    /// with `PinInputState::masked(true)`.
    pub fn new(state: &Entity<PinInputState>) -> Self {
        Self {
            state: state.clone(),
            input_type: PinInputType::Number,
            placeholder: None,
            size: Size::Md,
            invalid: false,
            disabled: false,
            layout: LayoutStyle::default(),
        }
    }
    /// Digits only (the default) or any character.
    pub fn input_type(mut self, input_type: PinInputType) -> Self {
        self.input_type = input_type;
        self
    }
    /// Shown in each empty box, like `·`.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }
    /// `Md` (32px boxes) or `Sm` (28px).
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

super::field::editor_field_control!(PinInput);

impl Layout for PinInput {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for PinInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let disabled = self.disabled;
        let input_type = self.input_type;
        let s = self.state.read(cx);
        let focused = !disabled && s.focus_handle(cx).is_focused(window);
        let length = s.len();
        let masked = s.is_masked();
        let caret_on = s.cursor_visible(cx);
        let chars: Vec<char> = s.value().chars().take(length).collect();
        let active = chars.len().min(length.saturating_sub(1));
        let (side, gap) = match self.size {
            Size::Sm => (px(28.), px(6.)),
            _ => (px(32.), px(8.)),
        };
        let id = self.state.entity_id();

        let cells = (0..length).map(|ix| {
            let content = match chars.get(ix) {
                Some(_) if masked => div().child("•").into_any_element(),
                Some(ch) => div().child(ch.to_string()).into_any_element(),
                None if focused && ix == active && caret_on => {
                    div().w(px(1.)).h(px(16.)).bg(c.fg_strong).into_any_element()
                }
                None => match &self.placeholder {
                    Some(p) => div().text_color(c.fg_weak).child(p.clone()).into_any_element(),
                    None => div().into_any_element(),
                },
            };
            let cell = div()
                .id(SharedString::from(format!("pin-{id}-{ix}")))
                .size(side)
                .flex()
                .items_center()
                .justify_center()
                .child(content);
            field_frame(
                cell,
                &c,
                SharedString::from(format!("pin-{id}-{ix}")),
                Radius::Lg.px(),
                FieldState { active: focused && ix == active, invalid: self.invalid, disabled },
            )
        });

        let state = self.state.clone();
        let paste_state = self.state.clone();
        let root = div()
            .id(("pin-input", id))
            .test_support()
            .flex()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !disabled {
                    state.update(cx, |state, cx| state.focus(window, cx));
                }
            })
            // Pasting fills every box with the code's characters; text codes also take typed letters, which
            // the base input (digits only) passes up
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let k = &event.keystroke;
                if disabled {
                    return;
                }
                let paste = k.key == "v" && (k.modifiers.platform || k.modifiers.control);
                let typed = match (&k.key_char, input_type) {
                    (Some(text), PinInputType::Text) if !paste && !k.modifiers.platform && !k.modifiers.control => {
                        text.chars().next().filter(|ch| input_type.accepts(*ch))
                    }
                    _ => None,
                };
                let code: String = if paste {
                    let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
                        return;
                    };
                    text.chars().filter(|ch| input_type.accepts(*ch)).take(length).collect()
                } else if let Some(ch) = typed {
                    let current = paste_state.read(cx).value();
                    if current.chars().count() >= length {
                        return;
                    }
                    format!("{current}{ch}")
                } else {
                    return;
                };
                if code.is_empty() {
                    return;
                }
                window.prevent_default();
                cx.stop_propagation();
                paste_state.update(cx, |state, cx| {
                    state.set_value(code.clone(), window, cx);
                    cx.emit(PinInputEvent::Change);
                    if code.chars().count() == length {
                        cx.emit(PinInputEvent::Complete);
                    }
                });
            })
            .child(
                base::OtpInput::new(&self.state)
                    .disabled(disabled)
                    .flex()
                    .gap(gap)
                    .body_text(crate::typography(cx))
                    .text_color(c.fg_strong)
                    .children(cells),
            );
        self.layout.apply(blur_on_outside(root, &self.state.read(cx).focus_handle(cx), window))
    }
}
