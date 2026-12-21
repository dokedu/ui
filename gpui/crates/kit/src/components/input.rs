//! Single-line text input. Editing, selection, IME and masking come from `gpui-base`; the kit adds
//! the frame, sizes and states.
//!
//! Create the state once (in the view's constructor) and render the input with it:
//!
//! ```ignore
//! let name = cx.new(|cx| InputState::new(window, cx).placeholder("Workspace name"));
//! Input::new(&name).leading(Icon::Search)
//! ```

use gpui_kit::{
    App, Entity, Focusable as _, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, RenderOnce,
    Styled, Window,
    base::input::{Input as BaseInput, InputBase},
    div,
    prelude::*,
    px,
};
use strata::{Layout, LayoutStyle, halo};

pub use gpui_kit::base::input::{InputEvent, InputState};

use crate::components::field_frame::{disabled_shield, editor_style};
use crate::components::icon::{Icon, icon_svg};
use crate::theme::colors;
use crate::tokens::{Material, Radius, Size};

#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    size: Size,
    leading: Option<Icon>,
    trailing: Option<Icon>,
    invalid: bool,
    disabled: bool,
    layout: LayoutStyle,
}

impl Input {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            size: Size::Md,
            leading: None,
            trailing: None,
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
    pub fn trailing(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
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

        let (edge, ring) = if self.invalid {
            (Some(c.danger.ring), Some(c.danger.ring_subtle))
        } else if focused && !self.disabled {
            (Some(c.ring_strong), Some(c.ring_subtle))
        } else {
            (None, None)
        };
        let radius = Radius::Lg.px();
        let (height, gap, pad) = match self.size {
            Size::Sm => (px(28.), px(6.), px(8.)),
            _ => (px(32.), px(8.), px(10.)),
        };
        let state = self.state.clone();
        let id = self.state.entity_id();
        let group = gpui_kit::SharedString::from(format!("input-{id}"));
        let hover_edge = c.shadow_ring_strong;
        let interactive = !self.disabled;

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
            .relative()
            .rounded(Radius::Lg.px())
            .bg(c.layer[2])
            .text_color(c.fg_strong)
            .text_size(px(14.))
            // A dimmed fill would show the shadow GPUI draws beneath it (CSS doesn't), so disabled drops it
            .when(!self.disabled, |f| f.shadow(c.material_shadows(Material::Small)))
            .when(self.disabled, |f| f.opacity(0.4))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if interactive {
                    state.update(cx, |state, cx| state.focus(window, cx));
                }
            })
            // The edge strengthens on hover (a group hover, since the edge is its own element), and a
            // 2px halo sits outside it when focused or invalid
            .group(group.clone())
            .child(c.material_edge(radius, edge).id("edge").when(interactive && edge.is_none(), |e| {
                e.group_hover(group.clone(), move |s| s.border_color(hover_edge))
            }))
            .when_some(ring, |f, color| f.child(halo(radius, 1., 2., color)))
            .when_some(self.leading, |f, icon| f.child(icon_svg(icon.path(), c.fg_weak)))
            .child(div().flex_1().min_w_0().child(BaseInput::new(&self.state)))
            .when_some(self.trailing, |f, icon| f.child(icon_svg(icon.path(), c.fg_weak)))
            .when(self.disabled, |f| f.child(disabled_shield()));

        self.layout.apply(frame)
    }
}
