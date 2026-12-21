use crate::palette::{GRAY, GRAY_A};
use gpui_kit::{Hsla as Color, Rgba};
use std::sync::OnceLock;
use strata::Scheme;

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
}

pub(crate) struct Scale {
    pub solid: [Color; 12],
    pub alpha: [Color; 12],
}

impl Neutral {
    pub(crate) fn scale(self, dark: bool) -> &'static Scale {
        static CACHE: [[OnceLock<Scale>; 2]; 6] = [const { [const { OnceLock::new() }; 2] }; 6];
        CACHE[self as usize][dark as usize].get_or_init(|| {
            let scheme = if dark { Scheme::Dark } else { Scheme::Light };
            let mut scale = Scale { solid: GRAY.map(|c| c.resolve(scheme)), alpha: GRAY_A.map(|c| c.resolve(scheme)) };
            let (hue, chroma): (f32, f32) = match self {
                Self::Gray => return scale,
                Self::Blue => (252., 0.126),
                Self::Teal => (172., 0.102),
                Self::Violet => (310., 0.114),
                Self::Terracotta => (36., 0.121),
                Self::Slate => (248., 0.054),
            };
            // Carry the original Radix lightness through OKLCH. Taper chroma
            // near white so text and light backgrounds remain close to neutral.
            // Keep large surfaces subdued. Control fills and swatches can
            // carry more color; the final two steps are text.
            let weights: [f32; 12] = [0.14, 0.17, 0.21, 0.27, 0.34, 0.43, 0.57, 0.80, 1., 1., 0.30, 0.13];
            for (c, weight) in scale.solid.iter_mut().zip(weights) {
                *c = strata::retint(*c, hue, chroma * weight);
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
