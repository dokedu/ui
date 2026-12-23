//! Pieces shared by the small form controls (checkbox, radio, slider thumb): the raised indicator with its
//! edge, hover, focus and invalid states, the focus handle a control draws its ring from, and the inline
//! label row they sit in.

use foundation::{halo, over};
use gpui_kit::{
    App, BoxShadow, Div, ElementId, FocusHandle, Hsla, InteractiveElement as _, ParentElement as _, Pixels,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::components::wrapped_text::WrappedText;
use crate::theme::Colors;
use crate::tokens::Material;

/// A focus handle kept across renders under `id`, so the control and its ring read the same one.
pub(crate) fn focus_handle(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(ElementId::NamedChild(id.clone().into(), "focus".into()), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

/// How strongly a disabled control shows, like Dokedu's `opacity-40`.
pub(crate) const DISABLED_OPACITY: f32 = 0.4;

/// `color` as it shows on a disabled control.
///
/// CSS fades a disabled control as one composited group; GPUI's `opacity` fades every primitive on its own, so
/// a thumb or check mark over a faded fill lets the fill show through, and a shadow shows through a faded body.
/// Controls fade their parts with this instead: the color at 40% over the `layer[1]` surface they sit on,
/// opaque, so stacked parts cover each other like they do in CSS.
pub(crate) fn dimmed(c: &Colors, color: Hsla) -> Hsla {
    over(color.opacity(DISABLED_OPACITY), c.layer[1])
}

/// `color` faded for a disabled control, kept translucent: for edges and shadows, which only paint outside
/// the body, so they fade exactly over any surface.
pub(crate) fn faded(color: Hsla, disabled: bool) -> Hsla {
    if disabled { color.opacity(DISABLED_OPACITY) } else { color }
}

fn faded_shadows(shadows: Vec<BoxShadow>, disabled: bool) -> Vec<BoxShadow> {
    shadows.into_iter().map(|s| BoxShadow { color: faded(s.color, disabled), ..s }).collect()
}

/// How a raised indicator looks right now.
pub(crate) struct IndicatorState {
    /// Filled with the primary color (checked, selected), without an edge.
    pub filled: bool,
    /// Keyboard focus: a strong edge and a subtle 2px halo.
    pub focused: bool,
    /// A danger edge and halo. Wins over focus.
    pub invalid: bool,
    /// Hovering the control's group strengthens the edge.
    pub hover_group: Option<SharedString>,
    /// Disabled: every part fades to 40% (see `dimmed`). Don't also fade a parent with `opacity`.
    pub disabled: bool,
}

/// Checkbox and radio outlines live inside the 16px indicator. A filled control replaces the entire outline.
pub(crate) fn choice_indicator(
    interaction: crate::Interaction,
    c: &Colors,
    radius: Pixels,
    state: IndicatorState,
) -> Div {
    let fill = if state.filled {
        c.primary
    } else if state.invalid {
        c.danger.solid
    } else if !state.disabled && matches!(interaction, crate::Interaction::Hover | crate::Interaction::Pressed) {
        c.neutral_fill[1]
    } else {
        c.neutral_fill[0]
    };
    let paint = |color| if state.disabled { dimmed(c, color) } else { color };
    let hover = c.neutral_fill[1];
    div()
        .relative()
        .flex_none()
        .size(px(16.))
        .mt(px(2.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius)
        .bg(paint(fill))
        .when_some(state.hover_group.filter(|_| !state.filled && !state.invalid), |d, group| {
            d.group_hover(group, move |s| s.bg(hover))
        })
        .when(!state.filled, |d| d.child(div().size(px(14.)).rounded(radius - px(1.)).bg(paint(c.layer[2]))))
        .when(state.invalid, |d| d.child(halo(radius, 0., 2., paint(c.danger.ring_subtle))))
        .when(state.focused, |d| d.child(halo(radius, 1., 2., c.accent.solid)))
}

/// A `material-small` indicator: a raised square or circle (by `radius`) with a 1px edge outside it. Like
/// Dokedu's, the edge disappears when filled and turns strong on hover, focus or when invalid.
pub(crate) fn indicator(c: &Colors, size: Pixels, radius: Pixels, state: IndicatorState) -> Div {
    let (edge, ring) = if state.invalid {
        (Some(c.danger.ring), Some(c.danger.ring_subtle))
    } else if state.focused {
        (Some(c.accent.solid), Some(c.accent.solid.opacity(0.2)))
    } else {
        (None, None)
    };
    let off = state.disabled;
    let hover_edge = c.shadow_ring_strong;
    let fill = if state.filled { c.primary } else { c.layer[2] };
    let el = div()
        .relative()
        .size(size)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius)
        .bg(if off { dimmed(c, fill) } else { fill })
        .shadow(faded_shadows(c.material_shadows(Material::Small), off));
    let el = match (edge, state.filled) {
        (Some(color), _) => el.child(c.material_edge(radius, Some(faded(color, off)))),
        (None, true) => el,
        (None, false) => el.child(
            c.material_edge(radius, Some(faded(c.shadow_ring, off)))
                .id("edge")
                .when_some(state.hover_group, |e, group| e.group_hover(group, move |s| s.border_color(hover_edge))),
        ),
    };
    el.when_some(ring, |el, color| el.child(halo(radius, 1., 2., faded(color, off))))
}

/// The text next to a checkbox, radio or switch. It's part of the clickable control. A disabled control fades
/// its label itself (the indicator fades through `dimmed`).
pub(crate) fn inline_label(label: SharedString, suffix: Option<SharedString>, c: &Colors) -> Div {
    div()
        .min_w_0()
        .flex()
        .flex_wrap()
        .gap(px(4.))
        .child(WrappedText::new(label))
        .when_some(suffix, |d, suffix| d.child(div().text_color(c.fg_subtle).child(WrappedText::new(suffix))))
}
