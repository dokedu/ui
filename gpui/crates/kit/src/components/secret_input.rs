//! An `Input` for API keys, tokens and passwords: masked until the eye button shows it, with an
//! optional copy button. Masking comes from `gpui-base`'s input; the kit owns the shown/hidden state.
//!
//! ```ignore
//! let key = cx.new(|cx| InputState::new(window, cx).default_value("example-api-key-1234"));
//! SecretInput::new(&key).copyable()
//! ```

use crate::typography::BodyText as _;
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, ClipboardItem, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, RenderOnce, SharedString, Styled, Window,
    base::input::{Input as BaseInput, InputBase, InputState},
    div, px,
};

use crate::components::button::{Button, Variant};
use crate::components::field_frame::{FieldState, blur_on_outside, editor_style, field_frame, field_size};
use crate::components::icon::Icon;
use crate::theme::colors;
use crate::tokens::{Radius, Size};

#[derive(IntoElement)]
pub struct SecretInput {
    state: Entity<InputState>,
    size: Size,
    copyable: bool,
    invalid: bool,
    disabled: bool,
    layout: LayoutStyle,
}

impl SecretInput {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            size: Size::Md,
            copyable: false,
            invalid: false,
            disabled: false,
            layout: LayoutStyle::default(),
        }
    }
    /// `Md` or `Sm`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = field_size(size);
        self
    }
    /// Adds a button that copies the value, even while it's hidden.
    pub fn copyable(mut self) -> Self {
        self.copyable = true;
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

super::field::editor_field_control!(SecretInput);

impl Layout for SecretInput {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for SecretInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let id = self.state.entity_id();
        let disabled = self.disabled;
        let revealed = window.use_keyed_state(ElementId::from(("secret-revealed", id.as_u64())), cx, |_, _| false);
        let shown = *revealed.read(cx);
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        self.state.update(cx, |state, cx| {
            state.set_editor_style(editor_style(&c));
            // Read-only rather than the base's disabled, which would dim the text a second time under the
            // frame's opacity
            if state.presentation().is_readonly() != disabled {
                state.set_readonly(disabled, cx);
            }
            if state.presentation().is_masked() == shown {
                state.set_masked(!shown, window, cx);
            }
        });
        let (height, gap, pad) = match self.size {
            Size::Sm => (px(28.), px(6.), px(8.)),
            _ => (px(32.), px(8.), px(10.)),
        };

        let state = self.state.clone();
        let copy_state = self.state.clone();
        let reveal = Button::icon(
            SharedString::from(format!("secret-{id}-reveal")),
            if shown { Icon::EyeOff } else { Icon::Eye },
            if shown { "Hide" } else { "Show" },
        )
        .variant(Variant::Ghost)
        .size(Size::Inline)
        .disabled(disabled)
        .on_click(move |_, _, cx| {
            revealed.update(cx, |shown, cx| {
                *shown = !*shown;
                cx.notify();
            })
        });
        let copy = self.copyable.then(|| {
            Button::icon(SharedString::from(format!("secret-{id}-copy")), Icon::Copy, "Copy")
                .variant(Variant::Ghost)
                .size(Size::Inline)
                .disabled(disabled)
                .on_click(move |_, _, cx| {
                    let value = copy_state.read(cx).unmask_value();
                    cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                })
        });

        let frame = InputBase::new(("secret-input", id))
            .focused(focused)
            .disabled(disabled)
            .h(height)
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .gap(gap)
            .pl(pad)
            // The buttons pull 6px into the padding, like Dokedu's -mr-1.5 on an inline button: 4px from the
            // edge at Md, 2px at Sm
            .pr(pad - px(6.))
            .body_text(crate::typography(cx))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !disabled {
                    state.update(cx, |state, cx| state.focus(window, cx));
                }
            })
            .child(div().flex_1().min_w_0().child(BaseInput::new(&self.state)))
            .child(div().flex().items_center().gap(px(2.)).children(copy).child(reveal));
        let frame = field_frame(
            frame,
            &c,
            SharedString::from(format!("secret-input-{id}")),
            Radius::Lg.px(),
            FieldState { active: focused, invalid: self.invalid, disabled },
        );
        self.layout.apply(blur_on_outside(frame, &self.state.read(cx).focus_handle(cx), window))
    }
}
