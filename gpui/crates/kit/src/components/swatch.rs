//! Swatches for documenting the color system: semantic tokens, drawn by the kit.
//!
//! Apps name a color through a typed token and the kit paints it; no API returns the color itself, so a
//! swatch can't become a way to read raw colors. It's meant for design docs like the kitchen's colors page,
//! not for decorating app screens.
//!
//! ```ignore
//! Swatch::token(ColorToken::Layer(Layer::L1))                  // a 20px dot
//! Swatch::token(ColorToken::Tone(ToneScale::Danger, ToneRole::Border))
//! ```

use std::time::Duration;

use foundation::{Layout, LayoutStyle, edge, halo};
use gpui_kit::{
    AnyElement, App, ElementId, Hsla, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled,
    Transformation, Window, base, div, prelude::*, px, svg,
};

use crate::components::icon::Icon;

use crate::theme::{Colors, ToneColors, colors, scheme};
use crate::tokens::{Easing, Layer, Material, Radius};

/// A color family with the full set of tone tokens. A superset of `Tone`: accent and attention have tokens
/// but aren't component tones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToneScale {
    Accent,
    Danger,
    Warning,
    Success,
    Attention,
    Info,
    Purple,
}

/// One role within a tone family, from the quiet background to the strong focus ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToneRole {
    Subtle,
    SubtleHover,
    SubtleActive,
    Solid,
    SolidStrong,
    Text,
    TextStrong,
    OnSolid,
    Border,
    BorderStrong,
    RingSubtle,
    Ring,
    RingStrong,
}

impl ToneRole {
    pub const ALL: [ToneRole; 13] = [
        ToneRole::Subtle,
        ToneRole::SubtleHover,
        ToneRole::SubtleActive,
        ToneRole::Solid,
        ToneRole::SolidStrong,
        ToneRole::Text,
        ToneRole::TextStrong,
        ToneRole::OnSolid,
        ToneRole::Border,
        ToneRole::BorderStrong,
        ToneRole::RingSubtle,
        ToneRole::Ring,
        ToneRole::RingStrong,
    ];
}

/// A semantic color token, by role. The kit resolves it for the current scheme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorToken {
    Layer(Layer),
    TintSubtle,
    Tint,
    TintStrong,
    TintSubtleSolid,
    TintSolid,
    TintStrongSolid,
    TintInverseSubtle,
    TintInverse,
    TintInverseStrong,
    TextStrong,
    Text,
    TextSubtle,
    TextWeak,
    BorderSubtle,
    Border,
    BorderStrong,
    RingSubtle,
    Ring,
    RingStrong,
    RingFocus,
    RingFocusSubtle,
    /// The gap between a focus ring and the content surface.
    RingOffset,
    NeutralSubtle,
    Neutral,
    NeutralStrong,
    Primary,
    PrimaryStrong,
    OnPrimary,
    Tone(ToneScale, ToneRole),
    DangerMuted,
    WarningMuted,
    Overlay,
}

/// How a token is drawn: as a fill, a border or a ring, the way components use it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Fill,
    Border,
    Ring,
}

impl ColorToken {
    fn resolve(self, c: &Colors) -> (Hsla, Kind) {
        use ColorToken::*;
        match self {
            Layer(layer) => (c.layer[layer as usize], Kind::Fill),
            TintSubtle => (c.tint_subtle, Kind::Fill),
            Tint => (c.tint, Kind::Fill),
            TintStrong => (c.tint_strong, Kind::Fill),
            TintSubtleSolid => (c.tint_subtle_solid, Kind::Fill),
            TintSolid => (c.tint_solid, Kind::Fill),
            TintStrongSolid => (c.tint_strong_solid, Kind::Fill),
            TintInverseSubtle => (c.inverse[0], Kind::Fill),
            TintInverse => (c.inverse[1], Kind::Fill),
            TintInverseStrong => (c.inverse[2], Kind::Fill),
            TextStrong => (c.fg_strong, Kind::Fill),
            Text => (c.fg, Kind::Fill),
            TextSubtle => (c.fg_subtle, Kind::Fill),
            TextWeak => (c.fg_weak, Kind::Fill),
            BorderSubtle => (c.border_subtle, Kind::Border),
            Border => (c.border, Kind::Border),
            BorderStrong => (c.border_strong, Kind::Border),
            RingSubtle => (c.ring_subtle, Kind::Ring),
            Ring => (c.ring, Kind::Ring),
            RingStrong => (c.ring_strong, Kind::Ring),
            RingFocus => (c.focus, Kind::Ring),
            RingFocusSubtle => (c.focus_subtle, Kind::Ring),
            RingOffset => (c.layer[1], Kind::Fill),
            NeutralSubtle => (c.neutral_fill[0], Kind::Fill),
            Neutral => (c.neutral_fill[1], Kind::Fill),
            NeutralStrong => (c.neutral_fill[2], Kind::Fill),
            Primary => (c.primary, Kind::Fill),
            PrimaryStrong => (c.primary_strong, Kind::Fill),
            OnPrimary => (c.on_primary, Kind::Fill),
            Tone(scale, role) => {
                let t: ToneColors = match scale {
                    ToneScale::Accent => c.accent.clone(),
                    ToneScale::Danger => c.danger.clone(),
                    ToneScale::Warning => c.warning.clone(),
                    ToneScale::Success => c.success.clone(),
                    ToneScale::Attention => c.attention.clone(),
                    ToneScale::Info => c.info.clone(),
                    ToneScale::Purple => c.purple.clone(),
                };
                match role {
                    ToneRole::Subtle => (t.subtle, Kind::Fill),
                    ToneRole::SubtleHover => (t.subtle_hover, Kind::Fill),
                    ToneRole::SubtleActive => (t.subtle_active, Kind::Fill),
                    ToneRole::Solid => (t.solid, Kind::Fill),
                    ToneRole::SolidStrong => (t.solid_strong, Kind::Fill),
                    ToneRole::Text => (t.text, Kind::Fill),
                    ToneRole::TextStrong => (t.text_strong, Kind::Fill),
                    ToneRole::OnSolid => (t.on_solid, Kind::Fill),
                    ToneRole::Border => (t.border, Kind::Border),
                    ToneRole::BorderStrong => (t.border_strong, Kind::Border),
                    ToneRole::RingSubtle => (t.ring_subtle, Kind::Ring),
                    ToneRole::Ring => (t.ring, Kind::Ring),
                    ToneRole::RingStrong => (t.solid, Kind::Ring),
                }
            }
            DangerMuted => (c.danger_muted, Kind::Fill),
            WarningMuted => (c.warning_muted, Kind::Fill),
            Overlay => (c.overlay, Kind::Fill),
        }
    }
}

#[derive(Clone, Copy)]
enum Source {
    Token(ColorToken),

    Edge(MaterialEdge, u8),
}

/// Edge treatments used by the material previews.
#[derive(Clone, Copy)]
pub enum MaterialEdge {
    Default,
    Strong,
    Focus,
    Danger,
}

/// A color sample drawn by the kit.
#[derive(IntoElement)]
pub struct Swatch {
    source: Source,
    copied: bool,
    settling: bool,
    layout: LayoutStyle,
}

impl Swatch {
    pub fn material_edge(edge: MaterialEdge, halo_width: u8) -> Self {
        Self { source: Source::Edge(edge, halo_width), copied: false, settling: false, layout: LayoutStyle::default() }
    }

    /// A 20px dot showing a semantic token the way components use it: fills filled, borders as a 2px
    /// border, rings as a 2px ring.
    pub fn token(token: ColorToken) -> Self {
        Self { source: Source::Token(token), copied: false, settling: false, layout: LayoutStyle::default() }
    }
    /// Shows a check over the swatch, after a click copied its name. It scales and fades in over 150ms.
    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }
    /// Keeps the check's fade-out running after `copied` turns off. Set it on the swatch copied last; the
    /// others skip the animation, which matters on a page of hundreds.
    pub fn settling(mut self, settling: bool) -> Self {
        self.settling = settling;
        self
    }
}

impl Layout for Swatch {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

/// The check that confirms a copy: scales from 70% and fades in over 150ms (ease-out-expo).
fn copied_check(id: ElementId, copied: bool, badge: bool, c: &Colors, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown = base::transition(
        id,
        if copied { 1f32 } else { 0. },
        Easing::OutExpo.transition(Duration::from_millis(150)),
        window,
        cx,
    );
    let scale = 0.7 + 0.3 * shown;
    let check = svg()
        .path(Icon::Check.path())
        .size(px(12.))
        .text_color(c.fg_strong)
        .with_transformation(Transformation::scale(gpui_kit::size(scale, scale)));
    let mark = if badge {
        // A 20px round chip in the small material, so the check reads on any step
        div()
            .relative()
            .size(px(20.) * scale)
            .flex()
            .items_center()
            .justify_center()
            .rounded(Radius::Full.px())
            .bg(c.layer[2])
            .shadow(c.material_shadows(Material::Large))
            .child(c.material_edge(Radius::Full.px(), None))
            .child(check)
            .into_any_element()
    } else {
        check.into_any_element()
    };
    div().absolute().inset_0().flex().items_center().justify_center().opacity(shown).child(mark).into_any_element()
}

fn checker(radius: gpui_kit::Pixels, cell: f32, c: &Colors) -> gpui_kit::Div {
    div().absolute().inset_0().rounded(radius).bg(gpui_kit::checkerboard(c.tint_strong_solid, cell))
}

impl RenderOnce for Swatch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let el = match self.source {
            Source::Edge(edge, width) => {
                let radius = Radius::Lg.px();
                let (line, glow) = match edge {
                    MaterialEdge::Default => (c.shadow_ring, None),
                    MaterialEdge::Strong => (c.shadow_ring_strong, None),
                    MaterialEdge::Focus => (c.focus, Some(c.focus_subtle)),
                    MaterialEdge::Danger => (c.danger.ring, Some(c.danger.ring_subtle)),
                };
                div()
                    .relative()
                    .w(px(64.))
                    .h(px(32.))
                    .rounded(radius)
                    .bg(c.layer[2])
                    .shadow(c.material_shadows(Material::Large))
                    .child(c.material_edge(radius, Some(line)))
                    .when_some(glow.filter(|_| width > 0), |d, color| d.child(halo(radius, 1., width.into(), color)))
                    .into_any_element()
            }
            Source::Token(token) => {
                let (color, kind) = token.resolve(&c);
                let radius = Radius::Full.px();
                let dot = div().size(px(20.)).rounded(radius);
                let dot = match kind {
                    Kind::Fill => dot
                        .relative()
                        .when(
                            matches!(
                                token,
                                ColorToken::Tint
                                    | ColorToken::TintStrong
                                    | ColorToken::TintSubtle
                                    | ColorToken::Overlay
                            ),
                            |d| d.bg(c.layer[2]).child(checker(radius, 3., &c)),
                        )
                        .child(
                            div().absolute().inset_0().rounded(radius).bg(color).shadow(vec![edge(1., c.ring_subtle)]),
                        ),
                    Kind::Border => dot.bg(c.layer[1]).shadow(vec![edge(2., color)]),
                    Kind::Ring => dot.relative().bg(c.layer[1]).child(halo(radius, 0., 2., color)),
                };
                let check_id = ElementId::Name(SharedString::from(format!("swatch-check-{token:?}")));
                div()
                    .relative()
                    .size(px(20.))
                    .flex_none()
                    .child(dot)
                    .when(self.copied || self.settling, |d| {
                        d.child(copied_check(check_id, self.copied, false, &c, window, cx))
                    })
                    .into_any_element()
            }
        };
        self.layout.apply(div().flex().child(el))
    }
}

impl Swatch {
    /// A neutral family picker with a selection check and keyboard focus ring.
    pub fn neutral(n: crate::Neutral, selected: bool, state: crate::Interaction) -> impl IntoElement {
        NeutralChoice(n, selected, state, false)
    }
    /// A selected color opens an editor. An unselected custom hue is a color wheel.
    pub fn editable(n: crate::Neutral, selected: bool, state: crate::Interaction) -> impl IntoElement {
        NeutralChoice(n, selected, state, true)
    }
}
#[derive(IntoElement)]
struct NeutralChoice(crate::Neutral, bool, crate::Interaction, bool);
impl RenderOnce for NeutralChoice {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(w, cx);
        let size = match self.2 {
            crate::Interaction::Hover => 26.,
            crate::Interaction::Pressed => 23.,
            _ => 24.,
        };
        let editing = matches!(self.2, crate::Interaction::Hover | crate::Interaction::Pressed);
        if self.3 && !self.1 && matches!(self.0, crate::Neutral::Hue(_)) {
            let r = size / 2.;
            let wheel = div()
                .relative()
                .size(px(size))
                .rounded_full()
                .children((0..72).map(|i| {
                    let a = i as f32 * std::f32::consts::TAU / 72.;
                    div()
                        .absolute()
                        .left(px((r - 2.) * (1. + a.sin())))
                        .top(px((r - 2.) * (1. - a.cos())))
                        .size(px(4.))
                        .rounded_full()
                        .bg(crate::Neutral::Hue(i * 5).preview(c.dark))
                }))
                .child(
                    div()
                        .absolute()
                        .inset(px(3.))
                        .rounded_full()
                        .bg(c.layer[2])
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path(if editing { Icon::Pencil } else { Icon::Plus }.path())
                                .size(px(12.))
                                .text_color(c.fg_strong),
                        ),
                )
                .when(self.2 == crate::Interaction::Focus, |el| el.child(halo(px(r), 2., 1.5, c.focus)));
            return div().size(px(34.)).flex().items_center().justify_center().child(wheel);
        }
        let pencil = editing && self.3 && self.0.hue().is_some();
        let fill = self.0.preview(scheme(w, cx) == foundation::Scheme::Dark);
        div().size(px(34.)).flex().items_center().justify_center().child(
            div()
                .relative()
                .size(px(size))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(fill)
                .shadow(vec![edge(c.rim_width, c.preview_ink.opacity(0.18))])
                .when(self.1, |el| {
                    el.child(
                        svg()
                            .path(if pencil { Icon::Pencil } else { Icon::Check }.path())
                            .size(px(if pencil { 14. } else { 16. }))
                            .text_color(c.preview_ink),
                    )
                })
                .when(self.2 == crate::Interaction::Focus, |el| el.child(halo(px(size / 2.), 2., 1.5, c.focus))),
        )
    }
}

impl Swatch {
    /// Hue spectrum for hosts that supply native slider input. The thumb
    /// spans the full measured width, with 0° at the left and 359° at right.
    pub fn spectrum(hue: Option<u16>, focused: bool) -> impl IntoElement {
        Spectrum(hue, focused, None)
    }
    /// A preview gradient from neutral to the full family color, sharing the hue slider thumb.
    pub fn tint_strength(n: crate::Neutral, strength: u8, focused: bool) -> impl IntoElement {
        Spectrum(n.hue(), focused, Some((n, strength.min(100))))
    }
}
#[derive(IntoElement)]
struct Spectrum(Option<u16>, bool, Option<(crate::Neutral, u8)>);
impl RenderOnce for Spectrum {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui_kit::{linear_color_stop, linear_gradient, relative};
        let c = colors(w, cx);
        let dark = scheme(w, cx) == foundation::Scheme::Dark;
        let at = |h| match self.2 {
            Some((n, _)) => {
                foundation::mix_oklch(crate::Neutral::Gray.preview(dark), n.preview(dark), f32::from(h) / 360.)
            }
            None => crate::Neutral::Hue(h).preview(dark),
        };
        let position =
            self.0.map(|h| self.2.map_or(f32::from(h % 360) / 359., |(_, strength)| f32::from(strength) / 100.));
        let track = div().flex().w_full().h(px(8.)).children((0..12).map(|i| {
            div()
                .flex_1()
                .h_full()
                .when(i == 0, |el| el.rounded_l(px(4.)))
                .when(i == 11, |el| el.rounded_r(px(4.)))
                .bg(linear_gradient(90., linear_color_stop(at(i * 30), 0.), linear_color_stop(at((i + 1) * 30), 1.)))
        }));
        div().relative().flex().items_center().w_full().h(px(32.)).child(track).when_some(position, |el, fraction| {
            el.child(
                div()
                    .absolute()
                    .left(relative(fraction))
                    .ml(px(-8.))
                    .top(px(8.))
                    .size(px(16.))
                    .rounded_full()
                    .shadow(c.material_shadows(Material::Small))
                    .bg(c.preview_ink)
                    .child(div().absolute().inset(px(2.)).rounded_full().bg(at((fraction * 359.).round() as u16)))
                    .when(self.1, |el| el.child(halo(px(8.), 2., 1.5, c.focus))),
            )
        })
    }
}
