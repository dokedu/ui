//! Multi-line text field that looks like `Input`. Editing, wrapping and auto-grow come from
//! `gpui-base`'s Textarea; the state decides the rows, the kit draws the frame. Like a browser
//! textarea, a grip in the corner resizes it vertically, a row at a time; turn it off with
//! `resizable(false)` for auto-growing textareas.
//!
//! ```ignore
//! // Three rows, like Dokedu's default
//! let note = cx.new(|cx| TextareaState::new(window, cx).rows(3).placeholder("Notes"));
//! // Grows from one row up to seven, then scrolls
//! let message = cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, 7).placeholder("Write a message"));
//! Textarea::new(&note)
//! ```

use crate::typography::BodyText as _;
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, AppContext as _, Context, DragMoveEvent, ElementId, Empty, Entity, EntityId, Focusable as _,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Pixels, Render, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, base::TestSupportExt as _, base::input::Textarea as BaseTextarea,
    div, prelude::*, px, svg,
};

pub use gpui_kit::base::input::TextareaState;

use crate::components::field_frame::{FieldState, blur_on_outside, editor_style, field_frame, field_size};
use crate::theme::colors;
use crate::tokens::{Radius, Size};

const LINE: Pixels = px(20.);

#[derive(IntoElement)]
pub struct Textarea {
    state: Entity<TextareaState>,
    size: Size,
    invalid: bool,
    disabled: bool,
    resizable: bool,
    layout: LayoutStyle,
}

/// What the resize grip drags: the textarea's state.
struct ResizeDrag(EntityId);

/// Dragging the grip shows nothing under the pointer.
struct NoPreview;

impl Render for NoPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl Textarea {
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state: state.clone(),
            size: Size::Md,
            invalid: false,
            disabled: false,
            resizable: true,
            layout: LayoutStyle::default(),
        }
    }
    /// Shows the corner grip that resizes the textarea vertically. On by default, like Dokedu's
    /// `resize-y`; turn it off for auto-growing textareas, which size themselves.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }
    /// `Md` or `Sm`, which only changes the padding.
    pub fn size(mut self, size: Size) -> Self {
        self.size = field_size(size);
        self
    }
    /// A danger edge and halo.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    /// Dims the field and stops editing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

super::field::editor_field_control!(Textarea);

impl Layout for Textarea {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let disabled = self.disabled;
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        self.state.update(cx, |state, cx| {
            state.set_editor_style(editor_style(&c));
            // Read-only rather than the base's disabled, which would dim the text a second time under the
            // frame's opacity
            if state.presentation().is_readonly() != disabled {
                state.set_readonly(disabled, cx);
            }
        });
        let (pad_x, pad_y) = match self.size {
            Size::Sm => (px(8.), px(4.)),
            _ => (px(10.), px(6.)),
        };
        let id = self.state.entity_id();
        let state = self.state.clone();
        // The height the rows gave the textarea before its first resize; the grip never goes below it
        let natural = window.use_keyed_state(ElementId::from(("textarea-natural", id.as_u64())), cx, |_, _| None);
        let resizable = self.resizable;
        let resize_state = self.state.clone();
        let frame = div()
            .id(("textarea", id))
            .test_support()
            .w_full()
            .min_w_0()
            .px(pad_x)
            .py(pad_y)
            .body_text(crate::typography(cx))
            .line_height(LINE)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !disabled {
                    state.update(cx, |state, cx| state.focus(window, cx));
                }
            })
            .child(BaseTextarea::new(&self.state))
            .when(resizable, |frame| {
                frame
                    .on_drag_move(move |event: &DragMoveEvent<ResizeDrag>, _, cx| {
                        if event.drag(cx).0 != id {
                            return;
                        }
                        let start = *natural.read(cx);
                        let start = start.unwrap_or_else(|| {
                            natural.update(cx, |n, _| *n = Some(event.bounds.size.height));
                            event.bounds.size.height
                        });
                        let rows = |height: Pixels| ((height - pad_y * 2.) / LINE).round().max(1.) as usize;
                        let wanted = event.event.position.y - event.bounds.top();
                        let rows = rows(wanted.max(start)).max(rows(start));
                        resize_state.update(cx, |state, cx| state.set_rows(rows, cx));
                    })
                    .child(
                        div()
                            .id(("textarea-grip", id))
                            .test_support()
                            .absolute()
                            .right(px(1.5))
                            .bottom(px(1.5))
                            .size(px(10.))
                            .cursor_ns_resize()
                            .on_drag(ResizeDrag(id), |_, _, _, cx| cx.new(|_| NoPreview))
                            // Grabbing the grip resizes; it doesn't start typing
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(svg().path("internal/textarea-grip.svg").size_full().text_color(c.fg_subtle)),
                    )
            });
        let frame = field_frame(
            frame,
            &c,
            SharedString::from(format!("textarea-{id}")),
            Radius::Lg.px(),
            FieldState { active: focused, invalid: self.invalid, disabled },
        );
        self.layout.apply(blur_on_outside(frame, &self.state.read(cx).focus_handle(cx), window))
    }
}
