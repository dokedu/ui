//! Edges, rings and shadows, matching how CSS draws them.
//!
//! Two GPUI differences from CSS matter here:
//!
//! - An outer shadow grows its bounds by its spread but keeps the element's corner radius (CSS grows the
//!   radius too), so a spread shadow used as an outline is thicker at the corners. Outlines are ring
//!   elements instead: [`halo`] draws one outside an element with concentric corners.
//! - `BoxShadow::blur_radius` is the Gaussian sigma; a CSS blur radius is twice that. [`drop_shadow`] takes
//!   CSS values and converts.

use gpui_kit::{BoxShadow, Corners, Div, Hsla, Pixels, Styled, div, point, px};

/// An edge drawn inside the element as an inset ring. GPUI keeps inset corners concentric.
pub fn edge(width: f32, color: Hsla) -> BoxShadow {
    BoxShadow { color, offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(width), inset: true }
}

/// A ring around an element, `gap` away from its edge and `width` thick, with concentric corners. Like
/// CSS `box-shadow: 0 0 0 <width>` (with `gap = 0`), but with correct corners.
///
/// Add it as a child of a `relative` element whose corner radius is `radius`. It is drawn outside the
/// element's bounds, takes no layout space and doesn't catch the mouse.
pub fn halo(radius: Pixels, gap: f32, width: f32, color: Hsla) -> Div {
    let outset = px(gap + width);
    div()
        .absolute()
        .top(-outset)
        .left(-outset)
        .right(-outset)
        .bottom(-outset)
        .rounded(radius + outset)
        .border(px(width))
        .border_color(color)
}

/// A [`halo`] around an element whose corners differ, like a button inside a button group. Square corners
/// stay square, as in CSS; round ones grow concentrically.
pub fn halo_corners(radii: Corners<Pixels>, gap: f32, width: f32, color: Hsla) -> Div {
    let outset = px(gap + width);
    let grow = |r: Pixels| if r > px(0.) { r + outset } else { px(0.) };
    div()
        .absolute()
        .top(-outset)
        .left(-outset)
        .right(-outset)
        .bottom(-outset)
        .rounded_tl(grow(radii.top_left))
        .rounded_tr(grow(radii.top_right))
        .rounded_br(grow(radii.bottom_right))
        .rounded_bl(grow(radii.bottom_left))
        .border(px(width))
        .border_color(color)
}

/// A drop shadow from CSS values: `box-shadow: 0 <y>px <blur>px <color>`.
pub fn drop_shadow(y: f32, blur: f32, color: Hsla) -> BoxShadow {
    BoxShadow { color, offset: point(px(0.), px(y)), blur_radius: px(blur / 2.), spread_radius: px(0.), inset: false }
}
