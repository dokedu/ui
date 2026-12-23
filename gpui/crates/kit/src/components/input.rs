//! Single-line text input. Editing, selection, IME and masking come from `gpui-base`; the kit adds
//! the frame, sizes and states.
//!
//! Create the state once (in the view's constructor) and render the input with it:
//!
//! ```ignore
//! let name = cx.new(|cx| InputState::new(window, cx).placeholder("Workspace name"));
//! Input::new(&name).leading(Icon::Search)
//! ```

use crate::typography::BodyText as _;
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, Entity, Focusable as _, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, RenderOnce,
    Styled, Window,
    base::input::{Input as BaseInput, InputBase},
    div,
    prelude::*,
    px,
};

pub use gpui_kit::base::input::{InputEvent, InputState};

use crate::components::field_frame::{FieldState, blur_on_outside, editor_style, field_frame};
use crate::components::icon::{Icon, icon_svg};
use crate::theme::colors;
use crate::tokens::{Radius, Size};

#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    size: Size,
    leading: Option<Icon>,
    prefix: Option<gpui_kit::SharedString>,
    trailing: Option<Icon>,
    body: Option<crate::BodySize>,
    unframed: bool,
    invalid: bool,
    disabled: bool,
    layout: LayoutStyle,
}

impl Input {
    pub fn body_size(mut self, body: crate::BodySize) -> Self {
        self.body = Some(body);
        self
    }
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            size: Size::Md,
            leading: None,
            prefix: None,
            trailing: None,
            body: None,
            unframed: false,
            invalid: false,
            disabled: false,
            layout: LayoutStyle::default(),
        }
    }
    /// `Md` or `Sm`; inputs don't come in `Lg`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Lg => Size::Md,
            Size::Inline => Size::Sm,
            other => other,
        };
        self
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    pub fn prefix(mut self, text: impl Into<gpui_kit::SharedString>) -> Self {
        self.prefix = Some(text.into());
        self
    }
    pub fn trailing(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
        self
    }
    /// Embed the editor in a composite control that provides its own surface
    /// and padding, such as a browser address bar or a command palette.
    pub fn unframed(mut self) -> Self {
        self.unframed = true;
        self
    }
    /// Marks the value as invalid: a danger edge and halo.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

super::field::editor_field_control!(Input);

impl Layout for Input {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let disabled = self.disabled;
        self.state.update(cx, |state, cx| {
            state.set_editor_style(editor_style(&c));
            // Disabled text can't change. Read-only rather than the base's disabled, which would dim the text
            // a second time under the frame's opacity.
            if state.presentation().is_readonly() != disabled {
                state.set_readonly(disabled, cx);
            }
        });

        let radius = Radius::Lg.px();
        let (height, gap, pad) = match self.size {
            Size::Sm => (px(28.), px(6.), px(8.)),
            _ => (px(32.), px(8.), px(10.)),
        };
        let (height, pad) = if self.unframed { (px(20.), px(0.)) } else { (height, pad) };
        let state = self.state.clone();
        let id = self.state.entity_id();
        let group = gpui_kit::SharedString::from(format!("input-{id}"));
        let interactive = !self.disabled;

        let mut typography = crate::typography(cx);
        if let Some(body) = self.body {
            typography.body = body;
        }
        let frame = InputBase::new(("input", id))
            .focused(focused)
            .disabled(self.disabled)
            .h(height)
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .gap(gap)
            .px(pad)
            .body_text(typography)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if interactive {
                    state.update(cx, |state, cx| state.focus(window, cx));
                }
            })
            .when_some(self.prefix, |f, text| {
                f.child(div().flex_none().text_color(c.fg_subtle).child(super::wrapped_text::label(text, false)))
            })
            .when_some(self.leading, |f, icon| f.child(icon_svg(icon.path(), c.fg_weak)))
            .child(div().flex_1().min_w_0().child(BaseInput::new(&self.state)))
            .when_some(self.trailing, |f, icon| f.child(icon_svg(icon.path(), c.fg_weak)));
        let frame = if self.unframed {
            frame.text_color(c.fg_strong).line_height(height)
        } else {
            field_frame(frame, &c, group, radius, FieldState { active: focused, invalid: self.invalid, disabled })
        };

        self.layout.apply(blur_on_outside(frame, &self.state.read(cx).focus_handle(cx), window))
    }
}
