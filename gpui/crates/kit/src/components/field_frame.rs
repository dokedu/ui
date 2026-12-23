//! The frame form controls share: a `Material::Small` fill and shadow, a 1px edge that strengthens on
//! hover, and a 2px halo when focused or invalid (danger). Like Dokedu's `material-small` with
//! its focus and `aria-invalid` states. Kit-internal.

use foundation::halo;
use gpui_kit::{Hsla, InteractiveElement, ParentElement, Pixels, SharedString, Styled, Svg, prelude::*, px, svg};

use crate::theme::Colors;
use crate::tokens::{Material, Size};

/// The state a field frame shows.
#[derive(Clone, Copy, Default)]
pub(crate) struct FieldState {
    /// Focused, or a popup it controls is open.
    pub active: bool,
    pub invalid: bool,
    pub disabled: bool,
}

/// Fields come in `Md` and `Sm`; `Lg` maps to `Md`, `Inline` to `Sm`.
pub(crate) fn field_size(size: Size) -> Size {
    match size {
        Size::Lg => Size::Md,
        Size::Inline => Size::Sm,
        other => other,
    }
}

/// A click on blank space has no GPUI focus target. Listen on the entire field
/// (including its padding, steppers and icons), and leave the click free to
/// focus the next control. Only the focused field needs an outside listener.
pub(crate) fn blur_on_outside<E: InteractiveElement>(
    field: E,
    focus: &gpui_kit::FocusHandle,
    window: &gpui_kit::Window,
) -> E {
    if !focus.is_focused(window) {
        return field;
    }
    let focus = focus.clone();
    field.on_mouse_down_out(move |event, window, cx| {
        if event.button == gpui_kit::MouseButton::Left && focus.is_focused(window) {
            window.blur(cx);
        }
    })
}
/// Dresses `el` as a field: fill, shadow, edge, hover and the focus or invalid halo; a disabled field is
/// dimmed and doesn't take clicks. `group` must be
/// unique to the field, so hovering one field doesn't light up another.
pub(crate) fn field_frame<E>(el: E, c: &Colors, group: SharedString, radius: Pixels, state: FieldState) -> E
where
    E: Styled + ParentElement + InteractiveElement + FluentBuilder,
{
    let (edge, ring) = if state.invalid {
        (Some(c.danger.ring), Some(c.danger.ring_subtle))
    } else if state.active && !state.disabled {
        (Some(c.accent.solid), Some(c.accent.solid.opacity(0.2)))
    } else {
        (None, None)
    };
    let hover_edge = c.shadow_ring_strong;
    let interactive = !state.disabled;
    el.relative()
        .rounded(radius)
        .bg(c.layer[2])
        .text_color(c.fg_strong)
        // GPUI fades each primitive on its own, so under a faded body the shadow would show through and gray
        // it; CSS fades the composited group. A disabled frame drops its (barely visible) shadow instead.
        .when(!state.disabled, |f| f.shadow(c.material_shadows(Material::Small)))
        .when(state.disabled, |f| f.opacity(0.4))
        .group(group.clone())
        .child(
            c.material_edge(radius, edge).id("edge").when(interactive && edge.is_none(), |e| {
                e.group_hover(group.clone(), move |s| s.border_color(hover_edge))
            }),
        )
        .when_some(ring, |f, color| f.child(halo(radius, 1., 2., color)))
        .when(state.disabled, |f| f.child(disabled_shield()))
}

/// Select triggers and standalone radio cards use a button surface. Only the surface moves on press.
pub(crate) fn outline_surface(
    c: &Colors,
    group: SharedString,
    state: FieldState,
    selected: bool,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let radius = crate::tokens::Radius::Lg.px();
    let edge = if state.invalid {
        Some(c.danger.ring)
    } else if state.active {
        Some(c.accent.solid)
    } else {
        selected.then_some(c.ring_strong)
    };
    let stronger = c.shadow_ring_strong;
    let hovered = foundation::over(c.tint_subtle, c.layer[2]);
    let pressed = foundation::over(c.tint, c.layer[2]);
    gpui_kit::div()
        .id("surface")
        .absolute()
        .inset_0()
        .rounded(radius)
        .bg(if selected { pressed } else { c.layer[2] })
        .when(!state.disabled, |s| {
            s.shadow(c.material_shadows(Material::Small))
                .when(!selected, |s| s.group_hover(group.clone(), move |s| s.bg(hovered)))
                .group_active(group.clone(), move |s| {
                    s.top(px(1.)).left(px(1.)).right(px(1.)).bottom(px(1.)).bg(pressed)
                })
        })
        .child(
            c.material_edge(radius, edge)
                .when(!state.disabled && edge.is_none(), |e| e.group_hover(group, move |s| s.border_color(stronger))),
        )
        .when(state.active, |s| {
            s.child(halo(
                radius,
                1.,
                2.,
                if state.invalid { c.danger.ring_subtle } else { c.accent.solid.opacity(0.2) },
            ))
        })
}

/// Block clicks that would focus the disabled editor, but let wheel and
/// trackpad events reach the surrounding scroll area. Add this last.
pub(crate) fn disabled_shield() -> gpui_kit::Stateful<gpui_kit::Div> {
    gpui_kit::div()
        .id("disabled")
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .block_mouse_except_scroll()
        .cursor_not_allowed()
}

/// An icon at a size other than the standard 16px, for small affordances inside fields (steppers,
/// chip delete buttons).
pub(crate) fn small_icon(path: &'static str, size: f32, color: Hsla) -> Svg {
    svg().path(path).size(px(size)).flex_none().text_color(color)
}

/// The editor colors every kit text field uses: strong text, weak placeholder, a transparent editor
/// over the frame's fill.
pub(crate) fn editor_style(c: &Colors) -> gpui_kit::base::input::InputEditorStyle {
    gpui_kit::base::input::InputEditorStyle {
        foreground: c.fg_strong,
        muted_foreground: c.fg_weak,
        background: Hsla::transparent_black(),
        border: Hsla::transparent_black(),
        selection: c.accent.solid.alpha(0.25),
        caret: c.fg_strong,
        ..Default::default()
    }
}
