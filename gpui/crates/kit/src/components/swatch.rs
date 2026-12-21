//! Swatches for documenting the color system: a semantic token or a raw scale step, drawn by the kit.
//!
//! Apps name a color through a typed token and the kit paints it; no API returns the color itself, so a
//! swatch can't become a way to read raw colors. It's meant for design docs like the kitchen's colors page,
//! not for decorating app screens.
//!
//! ```ignore
//! Swatch::token(ColorToken::Layer(Layer::L1))                  // a 20px dot
//! Swatch::token(ColorToken::Tone(ToneScale::Danger, ToneRole::Border))
//! Swatch::step(Scale::Blue, 9).flex_1()                         // a 40px tile from the Radix scale
//! ```

use std::{rc::Rc, time::Duration};

use gpui_kit::{
    AnyElement, App, ElementId, Hsla, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled,
    Transformation, Window, base, div, prelude::*, px, svg,
};
use strata::{Layout, LayoutStyle, LightDark, edge, halo};

use crate::components::hover::Hover;
use crate::components::icon::Icon;
use crate::palette::*;
use crate::theme::{Colors, ToneColors, colors, scheme};
use crate::tokens::{Easing, Layer, Material, Radius};

/// A raw Radix scale. Components never use these directly; the colors page shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scale {
    Gray,
    /// The transparent version of gray, behind the tints.
    GrayAlpha,
    Blue,
    Purple,
    Red,
    Green,
    Amber,
    Orange,
    Teal,
}

impl Scale {
    pub const ALL: [Scale; 9] = [
        Scale::Gray,
        Scale::GrayAlpha,
        Scale::Blue,
        Scale::Purple,
        Scale::Red,
        Scale::Green,
        Scale::Amber,
        Scale::Orange,
        Scale::Teal,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Scale::Gray => "Gray",
            Scale::GrayAlpha => "Gray alpha",
            Scale::Blue => "Blue",
            Scale::Purple => "Purple",
            Scale::Red => "Red",
            Scale::Green => "Green",
            Scale::Amber => "Amber",
            Scale::Orange => "Orange",
            Scale::Teal => "Teal",
        }
    }

    fn steps(self) -> &'static [LightDark; 12] {
        match self {
            Scale::Gray => &GRAY,
            Scale::GrayAlpha => &GRAY_A,
            Scale::Blue => &BLUE,
            Scale::Purple => &PURPLE,
            Scale::Red => &RED,
            Scale::Green => &GREEN,
            Scale::Amber => &AMBER,
            Scale::Orange => &ORANGE,
            Scale::Teal => &TEAL,
        }
    }
}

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
                    // Steps 8 and 9 of the scale: one above the border, and the solid fill
                    ToneRole::BorderStrong => (t.ring, Kind::Border),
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
    Step(Scale, usize),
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
    /// A 20px dot showing a semantic token the way components use it: fills filled, borders as a 2px
    /// border, rings as a 2px ring.
    pub fn token(token: ColorToken) -> Self {
        Self { source: Source::Token(token), copied: false, settling: false, layout: LayoutStyle::default() }
    }
    /// A 40px tall tile showing step `1..=12` of a Radix scale. Give it a width or `flex_1`.
    pub fn step(scale: Scale, step: u8) -> Self {
        Self {
            source: Source::Step(scale, usize::from(step.clamp(1, 12))),
            copied: false,
            settling: false,
            layout: LayoutStyle::default(),
        }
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
            .shadow(c.material_shadows(Material::Small))
            .child(c.material_edge(Radius::Full.px(), None))
            .child(check)
            .into_any_element()
    } else {
        check.into_any_element()
    };
    div().absolute().inset_0().flex().items_center().justify_center().opacity(shown).child(mark).into_any_element()
}

impl RenderOnce for Swatch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let el = match self.source {
            Source::Step(scale, step) => {
                let color = scale.steps()[step - 1].resolve(scheme(window, cx));
                let radius = Radius::Md.px();
                let check_id = ElementId::Name(SharedString::from(format!("swatch-check-{scale:?}-{step}")));
                // The fill grows 8% and lifts on hover, like Dokedu's `hover:scale-108 hover:shadow-md`
                let fill = div()
                    .id(ElementId::Name(SharedString::from(format!("swatch-{scale:?}-{step}"))))
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .bg(color)
                    .shadow(vec![edge(1., c.ring_subtle.opacity(0.6))])
                    .hover(|s| s.top(px(-1.6)).bottom(px(-1.6)).left(px(-1.6)).right(px(-1.6)));
                let lift =
                    div().absolute().inset_0().rounded(radius).opacity(0.).shadow(c.shadows(crate::tokens::Shadow::Md));
                div()
                    .id(ElementId::Name(SharedString::from(format!("swatch-step-{scale:?}-{step}"))))
                    .group("swatch-step")
                    .relative()
                    .flex_1()
                    .h(px(40.))
                    .min_w_0()
                    .child(lift.group_hover("swatch-step", |s| s.opacity(1.)))
                    .child(fill)
                    .when(self.copied || self.settling, |d| {
                        d.child(copied_check(check_id, self.copied, true, &c, window, cx))
                    })
                    .into_any_element()
            }
            Source::Token(token) => {
                let (color, kind) = token.resolve(&c);
                let radius = Radius::Full.px();
                let dot = div().size(px(20.)).rounded(radius);
                let dot = match kind {
                    Kind::Fill => dot.bg(color).shadow(vec![edge(1., c.ring_subtle)]),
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

type CopyHandler = Rc<dyn Fn(&u8, &mut Window, &mut App)>;

/// A Radix scale as a strip of its 12 steps, numbered underneath, like Dokedu's colors page. Each step is a
/// button; `on_copy` gets the step number so the app can copy its name, and `copied` shows the check.
///
/// ```ignore
/// ScaleStrip::new(Scale::Blue).copied(Some(9)).on_copy(|step, window, cx| { ... })
/// ```
#[derive(IntoElement)]
pub struct ScaleStrip {
    scale: Scale,
    copied: Option<u8>,
    settling: Option<u8>,
    on_copy: Option<CopyHandler>,
    layout: LayoutStyle,
}

impl ScaleStrip {
    pub fn new(scale: Scale) -> Self {
        Self { scale, copied: None, settling: None, on_copy: None, layout: LayoutStyle::default() }
    }
    /// The step copied last, whose check keeps fading out after `copied` clears.
    pub fn settling(mut self, step: Option<u8>) -> Self {
        self.settling = step;
        self
    }
    /// The step showing a check, after it was copied.
    pub fn copied(mut self, step: Option<u8>) -> Self {
        self.copied = step;
        self
    }
    pub fn on_copy(mut self, handler: impl Fn(&u8, &mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }
    /// A step's button id, `scale-<name>-<step>`, for tests.
    pub fn step_id(scale: Scale, step: u8) -> ElementId {
        ElementId::Name(SharedString::from(format!("scale-{}-{step}", scale.name().to_lowercase().replace(' ', "-"))))
    }
}

impl Layout for ScaleStrip {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for ScaleStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let steps = (1..=12u8).map(|step| {
            let mut button = Hover::new(Self::step_id(self.scale, step))
                .hoverable(false)
                .pressable(false)
                .radius(Radius::Md)
                .flex_1()
                .min_w_0()
                .child(
                    Swatch::step(self.scale, step)
                        .copied(self.copied == Some(step))
                        .settling(self.settling == Some(step))
                        .flex_1()
                        .min_w_0(),
                );
            if let Some(handler) = self.on_copy.clone() {
                button = button.on_click(move |_, window, cx| handler(&step, window, cx));
            }
            button
        });
        // Step numbers: 10px mono in the weak text color, with body text's line-height ratio
        let numbers = (1..=12u8).map(|step| {
            div()
                .flex_1()
                .min_w_0()
                .text_center()
                .font_family(crate::components::layout::MONO)
                .text_size(px(10.))
                .line_height(px(10. * 20. / 14.))
                .text_color(c.fg_weak)
                .child(step.to_string())
        });
        let el = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(div().flex().gap(px(6.)).children(steps))
            .child(div().flex().gap(px(6.)).children(numbers));
        self.layout.apply(el)
    }
}
