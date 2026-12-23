#![allow(clippy::excessive_precision, reason = "the OKLab matrices are published with this precision")]

use gpui_kit::{Hsla, Rgba, WindowAppearance, rgba};

/// The color scheme a token resolves against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scheme {
    Light,
    Dark,
}

impl Scheme {
    /// The scheme matching a window's system appearance.
    pub fn from_appearance(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Scheme::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Scheme::Dark,
        }
    }
}

/// A primitive color with one value per scheme, stored as `0xRRGGBBAA`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightDark {
    pub light: u32,
    pub dark: u32,
}

impl LightDark {
    pub const fn new(light: u32, dark: u32) -> Self {
        Self { light, dark }
    }

    /// The same value in both schemes.
    pub const fn fixed(color: u32) -> Self {
        Self { light: color, dark: color }
    }

    pub fn resolve(self, scheme: Scheme) -> Hsla {
        hex(match scheme {
            Scheme::Light => self.light,
            Scheme::Dark => self.dark,
        })
    }
}

/// An `0xRRGGBBAA` value as a GPUI color.
pub fn hex(rgba_hex: u32) -> Hsla {
    rgba(rgba_hex).into()
}

/// Mixes two colors in OKLCH, like CSS `color-mix(in oklch, a <1-t>, b <t>)`.
///
/// `t = 0.0` returns `a`, `t = 1.0` returns `b`. Hue takes the shorter way around; an achromatic side
/// borrows the other side's hue so grays don't swing through unrelated hues.
pub fn mix_oklch(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (la, ca, ha, aa) = to_oklch(a.into());
    let (lb, cb, hb, ab) = to_oklch(b.into());
    const ACHROMATIC: f32 = 1e-4;
    let (ha, hb) = match (ca < ACHROMATIC, cb < ACHROMATIC) {
        (true, false) => (hb, hb),
        (false, true) => (ha, ha),
        _ => (ha, hb),
    };
    let mut dh = hb - ha;
    if dh > 180.0 {
        dh -= 360.0;
    } else if dh < -180.0 {
        dh += 360.0;
    }
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    from_oklch(lerp(la, lb), lerp(ca, cb), ha + dh * t, lerp(aa, ab)).into()
}

/// Paints a (possibly translucent) color over an opaque one and returns the opaque result.
///
/// GPUI fills take one color, so a translucent hover tint over a surface is composited ahead of time.
pub fn over(top: Hsla, bottom: Hsla) -> Hsla {
    let (t, b): (Rgba, Rgba) = (top.into(), bottom.into());
    let a = t.a + b.a * (1.0 - t.a);
    if a <= 0.0 {
        return Hsla::transparent_black();
    }
    let blend = |tc: f32, bc: f32| (tc * t.a + bc * b.a * (1.0 - t.a)) / a;
    Rgba { r: blend(t.r, b.r), g: blend(t.g, b.g), b: blend(t.b, b.b), a }.into()
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

fn to_oklch(c: Rgba) -> (f32, f32, f32, f32) {
    let (r, g, b) = (to_linear(c.r), to_linear(c.g), to_linear(c.b));
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    let ok_l = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s;
    let ok_a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
    let ok_b = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;
    let chroma = (ok_a * ok_a + ok_b * ok_b).sqrt();
    let hue = ok_b.atan2(ok_a).to_degrees().rem_euclid(360.0);
    (ok_l, chroma, hue, c.a)
}

fn from_oklch(l: f32, c: f32, h: f32, alpha: f32) -> Rgba {
    let (sin, cos) = h.to_radians().sin_cos();
    let (a, b) = (c * cos, c * sin);
    let l_ = (l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m_ = (l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s_ = (l - 0.0894841775 * a - 1.2914855480 * b).powi(3);
    Rgba {
        r: to_srgb(4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_),
        g: to_srgb(-1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_),
        b: to_srgb(-0.0041960863 * l_ - 0.7034186147 * m_ + 1.7076147010 * s_),
        a: alpha,
    }
}

/// Retain lightness and reduce chroma at the sRGB gamut boundary.
pub fn retint(color: Hsla, hue: f32, chroma: f32) -> Hsla {
    let (l, _, _, alpha) = to_oklch(color.into());
    let mut hi = chroma.min((1. - l) * 1.75);
    let mut lo = 0.;
    let mut c = hi;
    for _ in 0..14 {
        let rgb = from_oklch(l, c, hue, alpha);
        if [rgb.r, rgb.g, rgb.b].iter().all(|v| *v > 0. && *v < 1.) {
            if c == hi {
                return rgb.into();
            }
            lo = c;
        } else {
            hi = c;
        }
        c = (lo + hi) * 0.5;
    }
    from_oklch(l, lo, hue, alpha).into()
}
#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Hsla, b: Hsla) -> bool {
        let (a, b): (Rgba, Rgba) = (a.into(), b.into());
        (a.r - b.r).abs() < 0.01 && (a.g - b.g).abs() < 0.01 && (a.b - b.b).abs() < 0.01
    }

    #[test]
    fn mixing_endpoints_returns_the_inputs() {
        let red = hex(0xe5484dff);
        let gray = hex(0x646464ff);
        assert!(close(mix_oklch(red, gray, 0.0), red));
        assert!(close(mix_oklch(red, gray, 1.0), gray));
    }

    #[test]
    fn round_trip_through_oklch_is_lossless() {
        for color in [0x0090ffff_u32, 0x202020ff, 0xfcfcfcff, 0x30a46cff] {
            let c = hex(color);
            assert!(close(mix_oklch(c, c, 0.5), c), "{color:08x}");
        }
    }
}
