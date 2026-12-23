use crate::palette::{GRAY, GRAY_A};
use foundation::Scheme;
use gpui_kit::{Hsla as Color, Rgba};
use std::sync::OnceLock;

/// Hue families for the neutral tokens. Status and accent scales are independent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Neutral {
    #[default]
    Gray,
    Blue,
    Teal,
    Violet,
    Terracotta,
    Slate,
    Hue(u16),
}

pub(crate) struct Scale {
    pub solid: [Color; 12],
    pub alpha: [Color; 12],
}

impl Neutral {
    pub(crate) const COUNT: usize = 366;
    pub(crate) fn slot(self) -> usize {
        match self {
            Self::Hue(h) => 6 + usize::from(h % 360),
            _ => Self::ALL.iter().position(|v| *v == self).unwrap(),
        }
    }
    fn tint(self) -> Option<(f32, f32)> {
        let (hue, chroma): (f32, f32) = match self {
            Self::Gray => return None,
            Self::Blue => (252., 0.126),
            Self::Teal => (172., 0.102),
            Self::Violet => (310., 0.114),
            Self::Terracotta => (36., 0.121),
            Self::Hue(h) => (f32::from(h % 360), 0.120),
            Self::Slate => (248., 0.054),
        };

        Some((hue, chroma))
    }
    pub fn hue(self) -> Option<u16> {
        self.tint().map(|(h, _)| h as u16)
    }
    // Show the seed at full strength, independently of subdued text tokens.
    pub(crate) fn preview(self, dark: bool) -> Color {
        let gray = Self::Gray.scale(dark).solid[8];
        self.tint().map_or(gray, |(h, c)| foundation::retint(gray, h, c))
    }
    pub(crate) fn scale(self, dark: bool) -> &'static Scale {
        static CACHE: [[OnceLock<Scale>; 2]; Neutral::COUNT] =
            [const { [const { OnceLock::new() }; 2] }; Neutral::COUNT];
        CACHE[self.slot()][dark as usize].get_or_init(|| {
            let scheme = if dark { Scheme::Dark } else { Scheme::Light };
            let mut scale = Scale { solid: GRAY.map(|c| c.resolve(scheme)), alpha: GRAY_A.map(|c| c.resolve(scheme)) };
            let Some((hue, chroma)) = self.tint() else { return scale };
            // Carry the original Radix lightness through OKLCH. Taper chroma
            // near white so text and light backgrounds remain close to neutral.
            // The middle steps serve both controls and weak text (step 9).
            // Keep a low, broad peak so placeholders still read as neutrals.
            let weights: [f32; 12] = [0.08, 0.10, 0.12, 0.15, 0.18, 0.21, 0.24, 0.27, 0.27, 0.25, 0.16, 0.07];
            for (c, weight) in scale.solid.iter_mut().zip(weights) {
                *c = foundation::retint(*c, hue, chroma * weight);
            }
            // Reconstruct alpha tokens over step 1 in display space. A plain
            // translucent white would desaturate dark surfaces on hover.
            let channels = |c: Color| {
                let v: Rgba = c.into();
                [v.r, v.g, v.b, v.a]
            };
            let base = channels(scale.solid[0]);
            for (overlay, target) in scale.alpha.iter_mut().zip(scale.solid) {
                let target = channels(target);
                let mut a = overlay.a;
                for i in 0..3 {
                    let delta = target[i] - base[i];
                    let room = if delta > 0. { 1. - base[i] } else { base[i] };
                    if room > 0. {
                        a = a.max(delta.abs() / room)
                    }
                }
                if a > 0. {
                    let channel = |i: usize| ((base[i] + (target[i] - base[i]) / a) * 255.).round() as u8;
                    *overlay = Rgba {
                        r: channel(0) as f32 / 255.,
                        g: channel(1) as f32 / 255.,
                        b: channel(2) as f32 / 255.,
                        a: a.min(1.),
                    }
                    .into();
                }
            }
            scale
        })
    }
}
