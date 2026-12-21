//! The frame form controls share: a `Material::Small` fill and shadow, a 1px edge that strengthens on
//! hover, and a 2px halo when focused (neutral) or invalid (danger). Like Dokedu's `material-small` with
//! its focus and `aria-invalid` states. Kit-internal; `Input` predates it and draws the same frame.

use gpui_kit::{Hsla, InteractiveElement, ParentElement, Pixels, SharedString, Styled, Svg, prelude::*, px, svg};
use strata::halo;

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
        (Some(c.ring_strong), Some(c.ring_subtle))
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

/// Covers a disabled field so clicks can't reach the editor inside (which would focus it). Add it last.
pub(crate) fn disabled_shield() -> gpui_kit::Stateful<gpui_kit::Div> {
    gpui_kit::div().id("disabled").absolute().top_0().left_0().size_full().occlude().cursor_not_allowed()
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
