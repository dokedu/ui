//! The kit's design vocabulary. Apps choose from these; none of them is a raw value.

use gpui_kit::{FontWeight, Pixels, px, rems};

pub use strata::Space;

/// A color role shared by every component that has one (`Button`, `Badge`, `Text`, ...).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tone {
    #[default]
    Neutral,
    Danger,
    Success,
    Warning,
    Info,
    Purple,
}

impl Tone {
    pub const ALL: [Tone; 6] = [Tone::Neutral, Tone::Danger, Tone::Success, Tone::Warning, Tone::Info, Tone::Purple];

    pub fn name(self) -> &'static str {
        match self {
            Tone::Neutral => "neutral",
            Tone::Danger => "danger",
            Tone::Success => "success",
            Tone::Warning => "warning",
            Tone::Info => "info",
            Tone::Purple => "purple",
        }
    }
}

/// Control height, shared by buttons, inputs and selects so they line up in a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Size {
    /// 36px
    Lg,
    /// 32px
    #[default]
    Md,
    /// 28px
    Sm,
    /// 24px, for controls inside running text or dense rows. Buttons only; other controls use `Sm`.
    Inline,
}

impl Size {
    pub const ALL: [Size; 4] = [Size::Lg, Size::Md, Size::Sm, Size::Inline];
    /// The sizes every control supports.
    pub const CONTROLS: [Size; 3] = [Size::Lg, Size::Md, Size::Sm];

    pub(crate) fn height(self) -> Pixels {
        px(match self {
            Size::Lg => 36.,
            Size::Md => 32.,
            Size::Sm => 28.,
            Size::Inline => 24.,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Size::Lg => "lg",
            Size::Md => "md",
            Size::Sm => "sm",
            Size::Inline => "inline",
        }
    }
}

/// A page-level surface, from the page itself (`L0`) to selected content inside a raised track (`L3`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Layer {
    #[default]
    L0,
    L1,
    L2,
    L3,
}

/// A raised surface: fill, a 1px ring edge and elevation. Higher materials float further.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Material {
    /// Fill and edge, no elevation.
    Base,
    /// Controls.
    #[default]
    Small,
    Medium,
    /// Cards and panels.
    Large,
    Tooltip,
    /// Menus and popovers.
    Menu,
    /// Dialogs.
    Modal,
    /// Full-screen surfaces.
    Fullscreen,
}

impl Material {
    pub const ALL: [Material; 8] = [
        Material::Base,
        Material::Small,
        Material::Medium,
        Material::Large,
        Material::Tooltip,
        Material::Menu,
        Material::Modal,
        Material::Fullscreen,
    ];

    /// The elevation under the edge, if any.
    pub fn shadow(self) -> Option<Shadow> {
        match self {
            Material::Base => None,
            Material::Small => Some(Shadow::X2s),
            Material::Medium => Some(Shadow::Xs),
            Material::Large => Some(Shadow::Sm),
            Material::Tooltip => Some(Shadow::Md),
            Material::Menu => Some(Shadow::Lg),
            Material::Modal => Some(Shadow::Xl),
            Material::Fullscreen => Some(Shadow::X2l),
        }
    }
}

/// The raw elevation scale under the materials: each step stacks one more soft layer. Surfaces use a
/// `Material`; the shadows page shows these on their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shadow {
    X2s,
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
    X2l,
}

impl Shadow {
    pub const ALL: [Shadow; 7] = [Shadow::X2s, Shadow::Xs, Shadow::Sm, Shadow::Md, Shadow::Lg, Shadow::Xl, Shadow::X2l];

    /// The layers as CSS `(y offset, blur)` pairs, largest first, like Dokedu's `--shadow-*`.
    pub(crate) fn layers(self) -> &'static [(f32, f32)] {
        match self {
            Shadow::X2s => &[(0.5, 1.)],
            Shadow::Xs => &[(1., 1.), (0.5, 1.)],
            Shadow::Sm => &[(6., 6.), (3., 3.), (1., 1.)],
            Shadow::Md => &[(12., 12.), (6., 6.), (3., 3.), (1., 1.)],
            Shadow::Lg => &[(24., 24.), (12., 12.), (6., 6.), (3., 3.), (1., 1.)],
            Shadow::Xl => &[(32., 32.), (24., 24.), (12., 12.), (6., 6.), (3., 3.), (1., 1.)],
            Shadow::X2l => &[(48., 48.), (32., 32.), (24., 24.), (12., 12.), (6., 6.), (3., 3.), (1., 1.)],
        }
    }
}

/// Text color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Fg {
    Strong,
    #[default]
    Default,
    /// Secondary text.
    Subtle,
    /// Placeholders and disabled hints.
    Weak,
    /// A tone's text color, for status text.
    Tone(Tone),
}

/// The type scale. `Sm` is the default for UI text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextSize {
    Xs,
    #[default]
    Sm,
    Base,
    Lg,
    Xl,
    X2l,
    X3l,
}

impl TextSize {
    /// Font size and line height in rems, like Tailwind's `text-*`.
    pub(crate) fn metrics(self) -> (f32, f32) {
        match self {
            TextSize::Xs => (0.75, 1.0),
            TextSize::Sm => (0.875, 1.25),
            TextSize::Base => (1.0, 1.5),
            TextSize::Lg => (1.125, 1.75),
            TextSize::Xl => (1.25, 1.75),
            TextSize::X2l => (1.5, 2.0),
            TextSize::X3l => (1.875, 2.25),
        }
    }

    pub(crate) fn apply<E: gpui_kit::Styled>(self, element: E) -> E {
        self.apply_leading(element, Leading::Auto)
    }

    pub(crate) fn apply_leading<E: gpui_kit::Styled>(self, element: E, leading: Leading) -> E {
        let (size, line) = self.metrics();
        let line = match leading {
            Leading::Auto => line,
            Leading::Tight => size * 1.25,
            Leading::Normal => size * 1.5,
            Leading::Relaxed => size * 1.625,
        };
        element.text_size(rems(size)).line_height(rems(line))
    }
}

/// Line height. `Auto` keeps the type scale's own (20px for `Sm`, 36px for `X3l`); the others multiply the
/// font size like Tailwind's `leading-tight` (1.25), `leading-normal` (1.5) and `leading-relaxed` (1.625).
/// Paragraphs of reading text and page descriptions are `Relaxed`.
///
/// ```ignore
/// Text::new(description).leading(Leading::Relaxed).color(Fg::Subtle)   // 14px text on 22.75px lines
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Leading {
    #[default]
    Auto,
    Tight,
    Normal,
    Relaxed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Weight {
    #[default]
    Regular,
    Medium,
    Semibold,
    Bold,
}

impl Weight {
    pub(crate) fn font_weight(self) -> FontWeight {
        match self {
            Weight::Regular => FontWeight::NORMAL,
            Weight::Medium => FontWeight::MEDIUM,
            Weight::Semibold => FontWeight::SEMIBOLD,
            Weight::Bold => FontWeight::BOLD,
        }
    }
}

/// Corner radius. Controls use `Lg`; nest a smaller radius inside a larger one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Radius {
    None,
    Sm,
    Md,
    #[default]
    Lg,
    Xl,
    X2l,
    Full,
}

impl Radius {
    pub(crate) fn px(self) -> Pixels {
        px(match self {
            Radius::None => 0.,
            Radius::Sm => 4.,
            Radius::Md => 6.,
            Radius::Lg => 8.,
            Radius::Xl => 12.,
            Radius::X2l => 16.,
            Radius::Full => 9999.,
        })
    }
}

/// Easing curves, from Dokedu's motion scale. Ease-out for things entering or responding, ease-in for
/// things leaving, ease-in-out for things moving on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Easing {
    OutQuad,
    OutCubic,
    OutQuart,
    OutQuint,
    OutExpo,
    OutCirc,
    InQuad,
    InCubic,
    InQuart,
    InQuint,
    InExpo,
    InCirc,
    InOutQuad,
    InOutCubic,
    InOutQuart,
    InOutQuint,
    InOutExpo,
    InOutCirc,
}

impl Easing {
    pub const OUT: [Easing; 6] =
        [Easing::OutQuad, Easing::OutCubic, Easing::OutQuart, Easing::OutQuint, Easing::OutExpo, Easing::OutCirc];
    pub const IN: [Easing; 6] =
        [Easing::InQuad, Easing::InCubic, Easing::InQuart, Easing::InQuint, Easing::InExpo, Easing::InCirc];
    pub const IN_OUT: [Easing; 6] = [
        Easing::InOutQuad,
        Easing::InOutCubic,
        Easing::InOutQuart,
        Easing::InOutQuint,
        Easing::InOutExpo,
        Easing::InOutCirc,
    ];

    /// The CSS cubic-bezier control points.
    pub fn control_points(self) -> [f32; 4] {
        match self {
            Easing::OutQuad => [0.25, 0.46, 0.45, 0.94],
            Easing::OutCubic => [0.215, 0.61, 0.355, 1.],
            Easing::OutQuart => [0.165, 0.84, 0.44, 1.],
            Easing::OutQuint => [0.23, 1., 0.32, 1.],
            Easing::OutExpo => [0.19, 1., 0.22, 1.],
            Easing::OutCirc => [0.075, 0.82, 0.165, 1.],
            Easing::InQuad => [0.55, 0.085, 0.68, 0.53],
            Easing::InCubic => [0.55, 0.055, 0.675, 0.19],
            Easing::InQuart => [0.895, 0.03, 0.685, 0.22],
            Easing::InQuint => [0.755, 0.05, 0.855, 0.06],
            Easing::InExpo => [0.95, 0.05, 0.795, 0.035],
            Easing::InCirc => [0.6, 0.04, 0.98, 0.335],
            Easing::InOutQuad => [0.455, 0.03, 0.515, 0.955],
            Easing::InOutCubic => [0.645, 0.045, 0.355, 1.],
            Easing::InOutQuart => [0.77, 0., 0.175, 1.],
            Easing::InOutQuint => [0.86, 0., 0.07, 1.],
            Easing::InOutExpo => [1., 0., 0., 1.],
            Easing::InOutCirc => [0.785, 0.135, 0.15, 0.86],
        }
    }

    /// The curve for a gpui-base transition.
    pub(crate) fn transition(self, duration: std::time::Duration) -> gpui_kit::base::Transition {
        let [x1, y1, x2, y2] = self.control_points();
        gpui_kit::base::Transition::new(duration).easing(gpui_kit::base::Easing::CubicBezier { x1, y1, x2, y2 })
    }

    /// The token name, like `ease-out-quad`.
    pub fn name(self) -> &'static str {
        match self {
            Easing::OutQuad => "ease-out-quad",
            Easing::OutCubic => "ease-out-cubic",
            Easing::OutQuart => "ease-out-quart",
            Easing::OutQuint => "ease-out-quint",
            Easing::OutExpo => "ease-out-expo",
            Easing::OutCirc => "ease-out-circ",
            Easing::InQuad => "ease-in-quad",
            Easing::InCubic => "ease-in-cubic",
            Easing::InQuart => "ease-in-quart",
            Easing::InQuint => "ease-in-quint",
            Easing::InExpo => "ease-in-expo",
            Easing::InCirc => "ease-in-circ",
            Easing::InOutQuad => "ease-in-out-quad",
            Easing::InOutCubic => "ease-in-out-cubic",
            Easing::InOutQuart => "ease-in-out-quart",
            Easing::InOutQuint => "ease-in-out-quint",
            Easing::InOutExpo => "ease-in-out-expo",
            Easing::InOutCirc => "ease-in-out-circ",
        }
    }

    /// Progress along the curve at time `t` (both 0 to 1), like CSS `cubic-bezier()`.
    pub fn at(self, t: f32) -> f32 {
        let [x1, y1, x2, y2] = self.control_points();
        let bezier = |a: f32, b: f32, s: f32| {
            let inv = 1. - s;
            3. * inv * inv * s * a + 3. * inv * s * s * b + s * s * s
        };
        // Solve x(s) = t by bisection; x is monotonic for valid easing curves
        let (mut lo, mut hi) = (0f32, 1f32);
        for _ in 0..32 {
            let mid = (lo + hi) / 2.;
            if bezier(x1, x2, mid) < t { lo = mid } else { hi = mid }
        }
        bezier(y1, y2, (lo + hi) / 2.)
    }
}

#[cfg(test)]
mod easing_tests {
    use super::Easing;

    #[test]
    fn curves_start_at_zero_and_end_at_one() {
        for easing in Easing::OUT.into_iter().chain(Easing::IN).chain(Easing::IN_OUT) {
            assert!(easing.at(0.).abs() < 1e-3, "{}", easing.name());
            assert!((easing.at(1.) - 1.).abs() < 1e-3, "{}", easing.name());
        }
    }

    #[test]
    fn ease_out_leads_and_ease_in_lags() {
        assert!(Easing::OutCubic.at(0.5) > 0.5);
        assert!(Easing::InCubic.at(0.5) < 0.5);
        // Ease-in-out is slow at both ends
        assert!(Easing::InOutCubic.at(0.25) < 0.25);
        assert!(Easing::InOutCubic.at(0.75) > 0.75);
        // Reference value computed independently from the CSS cubic-bezier definition
        assert!((Easing::InOutCubic.at(0.5) - 0.5169).abs() < 1e-3);
    }
}
