//! Renderer-independent Dokedu themes. Inputs are 24-bit sRGB, output is straight RGBA.
//! Reference: `vue/utils/theme-colors.ts` in the Vue themes branch.
mod color;
use color::{Lch, round};
pub type Rgba = [u8; 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColors {
    pub background: u32,
    pub accent: u32,
    pub contrast: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePair {
    pub light: ThemeColors,
    pub dark: ThemeColors,
}
impl ThemePair {
    pub const fn new(light: u32, dark: u32, accent: u32) -> Self {
        Self { light: ThemeColors::new(light, accent, 50), dark: ThemeColors::new(dark, accent, 50) }
    }
}
impl Default for ThemePair {
    fn default() -> Self {
        PRESETS[0].1
    }
}

pub const PRESETS: [(&str, ThemePair); 7] = [
    ("Dokedu", ThemePair::new(0xf9f9f9, 0x111111, 0x0090ff)),
    ("Iris", ThemePair::new(0xe3e0ec, 0x24222b, 0x8366e8)),
    ("Ocean", ThemePair::new(0xdfe7ec, 0x1e242a, 0x358bd4)),
    ("Pine", ThemePair::new(0xdde6e1, 0x202926, 0x279875)),
    ("Sand", ThemePair::new(0xe9e2d6, 0x2d2924, 0xd59029)),
    ("Rose", ThemePair::new(0xeee3e5, 0x2b2126, 0xd85479)),
    ("Graphite", ThemePair::new(0xeeeeee, 0x191919, 0x626976)),
];

impl ThemeColors {
    pub const fn new(background: u32, accent: u32, contrast: u8) -> Self {
        Self { background, accent, contrast }
    }
    pub fn generate(self) -> [Palette; 4] {
        self.resolve(Lch::rgb(self.background)).0
    }
    /// Continuous sRGB seed for interactive editors. Retain the four surface
    /// fills at renderer precision, even between adjacent 8-bit values.
    pub fn generate_srgb(self, background: [f32; 3]) -> ([Palette; 4], [[f32; 3]; 4]) {
        self.resolve(Lch::srgb(background.map(|v| f64::from(v.clamp(0., 1.)))))
    }
    fn resolve(self, base: Lch) -> ([Palette; 4], [[f32; 3]; 4]) {
        let accent = Lch::rgb(self.accent);
        let contrast = f64::from(self.contrast.min(100));
        let extra = (contrast - 30.).max(0.);
        let effective = contrast - 0.75 * extra;
        let depth = 0.8 + 0.2 * effective / 35.;
        let room = 100. - base.l;
        let dark = base.l <= 50.;
        // Reserve headroom for the control above its panel, even on pale tinted backgrounds.
        let offsets = if dark {
            [3.7 * depth, 8.17 * depth, 15.27 * depth]
        } else if base.c == 0. && room < 3. {
            [1.04 * depth, 3.2 * depth, 5. * depth]
        } else {
            let panel = (8. * (effective / 30.).max(0.45)).min(room * 0.62 * depth);
            let control = (panel + depth * 2.29).min(room * 0.79);
            [panel, control, control + depth * 3.8]
        };
        let [panel, control, selected] = offsets.map(|x| base.shift(x, if dark { 0.5 * depth } else { 0. }));
        let surfaces = [base, panel, control, selected];
        let layer = surfaces.map(paint);
        (
            surfaces.map(|s| palette(s, layer, accent, contrast, depth)),
            surfaces.map(|s| s.srgb_channels().map(|v| v as f32)),
        )
    }
}

fn paint(color: Lch) -> Rgba {
    color.css().rgba()
}
fn mono(white: bool, alpha: f64) -> Rgba {
    let v = if white { 255 } else { 0 };
    [v, v, v, (alpha.clamp(0., 1.) * 255.).round() as u8]
}

fn status(base: Lch, seed: u32, step: f64, amber: bool) -> ToneColors {
    let seed = Lch::rgb(seed);
    let dark = base.l <= 50.;
    let white = base.white_ink();
    let yellow = if amber { ((base.l - 80.) / 20.).clamp(0., 1.) } else { 0. };
    let tint = |offset: f64, weight: f64| paint(Lch { l: base.l + step * offset, ..base.mix(seed, weight) });
    let label = |l: f64, c: f64| {
        let l = if white { l.max((base.l + 37.).min(96.)) } else { l.min(base.l - 37.) };
        paint(Lch { l, c: c.min(2. * l.min(100. - l) + 12.), h: seed.h })
    };
    let fill = Lch { l: if amber { seed.l } else { seed.l.min(if dark { 42. } else { 46. }) }, ..seed };
    let border = tint(16., 0.43);
    let ring = tint(23., 0.56);
    ToneColors {
        subtle: tint(if dark { 6. } else { 3.5 - yellow }, 0.15 + 0.16 * yellow),
        subtle_hover: tint(if dark { 9. } else { 6. }, 0.22 + 0.16 * yellow),
        subtle_active: tint(if dark { 12. } else { 8.5 }, 0.29 + 0.16 * yellow),
        solid: paint(fill),
        solid_strong: paint(fill.shift(-5., 0.)),
        text: label(if white { 78. } else { 45. }, seed.c.min(58.)),
        text_strong: label(if white { 91. } else { 24. }, 32.),
        muted: label(if white { 74. } else { 42. }, 25.),
        on_solid: if amber { [32, 32, 32, 255] } else { [255; 4] },
        border,
        border_strong: ring,
        ring_subtle: border,
        ring,
    }
}

fn palette(base: Lch, layer: [Rgba; 4], accent: Lch, contrast: f64, depth: f64) -> Palette {
    let dark = base.l <= 50.;
    let white = base.white_ink();
    let direction = if dark { 1. } else { -1. };
    let step = direction * depth;
    let extra = (contrast - 30.).max(0.);
    let strength = (0.55 + 0.45 * (contrast + 0.4 * extra) / 58.) * if dark { 4.84 } else { -5.22 };
    let edge = |amount: f64| {
        paint(Lch {
            l: base.l + strength * amount,
            c: if base.c > 0. { base.c + strength * if dark { 0.5 } else { 1. } } else { 0. },
            ..base
        })
    };
    let softness = ((82. - base.l) / 22.).clamp(0., 1.);
    let room = if dark { 100. - base.l } else { base.l };
    let rim = |amount: f64| mono(dark, round(100. * strength.abs() * amount / room) / 100.);
    let border = edge(if dark { 4. } else { 2.15 });
    let solid = edge(if dark { 5.27 } else { 2.9 });
    let strong = edge(if dark { 7.37 } else { 4.22 });
    let distance = (3. + (100. - contrast) / 70.) / 4. * (0.5 + (base.l - 50.).abs() / 100.);
    let label =
        |offset: f64, c: f64| Lch { l: if white { 100. } else { 0. } - direction * offset * distance, c, ..base }.css();
    let neutral = if dark { ((30. - base.l) / 16.).clamp(0., 1.) * (1. - base.c / 6.).clamp(0., 1.) } else { 0. };
    let text = label(if dark { 6.7 * neutral } else { 10. }, 0.);
    let chroma = if base.c > 0. { base.c / 2. + 1. } else { 0. };
    let shade = |amount: f64| paint(base.shift(step * amount, if dark { 0.5 * depth } else { 0. }));
    let overlay = |amount: f64| mono(dark, round(amount * depth) / 100.);
    let inverse = [5., 10., 15.].map(|x| mono(!dark, round(x * depth) / 100.));
    let accent_text = Lch {
        l: if white { 77_f64.max(base.l + 30.) } else { 42_f64.min(base.l - 30.) },
        c: accent.c.min(70.),
        ..accent
    }
    .css();
    let mix = |amount: f64| base.css().mix(accent, amount).rgba();
    let amount = ((1. + base.c / 30.) * if base.l > 50. { 0.18 } else { 0.05 }).min(0.35);
    let accent_ink = accent.white_ink();
    let accent_fill = accent.rgba();
    let focus = paint(Lch { l: if dark { 72. } else { 48. }, ..accent });
    let accent = ToneColors {
        subtle: paint(base.mix(accent, amount)),
        subtle_hover: mix(0.2),
        subtle_active: mix(0.26),
        solid: accent_fill,
        solid_strong: accent.mix(Lch::rgb(if accent_ink { 0 } else { 0xffffff }), 0.09).rgba(),
        text: accent_text.rgba(),
        text_strong: text.mix(accent_text, 0.5).rgba(),
        muted: accent_text.rgba(),
        on_solid: mono(accent_ink, 1.),
        border: mix(0.4),
        border_strong: mix(0.62),
        ring_subtle: mix(0.35),
        ring: mix(0.6),
    };
    let danger = status(base, 0xe5484d, step, false);
    let warning = status(base, 0xffc53d, step, true);
    let mut focus_subtle = accent_fill;
    focus_subtle[3] = 61;
    Palette {
        preview_ink: mono(true, 1.),
        dark,
        layer,
        inverse,
        surface_hover: shade(if dark { 4.25 } else { 3.5 }),
        surface_pressed: shade(if dark { 8. } else { 5.25 }),
        tint_subtle: overlay(if dark { 3. } else { 2. }),
        tint: overlay(if dark { 5. } else { 3.5 }),
        tint_strong: overlay(if dark { 9. } else { 7. }),
        tint_subtle_solid: shade(if dark { 4.47 } else { 4.17 }),
        tint_solid: shade(if dark { 8.3 } else { 6.97 }),
        tint_strong_solid: shade(if dark { 11.57 } else { 9.79 }),
        fg_strong: text.rgba(),
        fg: text.rgba(),
        fg_subtle: label(40. - 10. * neutral, chroma).rgba(),
        fg_weak: label(66. - 6. * neutral, chroma).rgba(),
        border_subtle: edge(if dark { 2.48 } else { 1.45 + 0.12 * softness }),
        border,
        border_strong: solid,
        ring_subtle: border,
        ring: solid,
        ring_strong: strong,
        focus,
        focus_subtle,
        primary: text.rgba(),
        primary_strong: text.mix(base, 0.1).rgba(),
        on_primary: paint(base),
        accent,
        danger,
        warning,
        success: status(base, 0x30a46c, step, false),
        attention: status(base, 0xf76b15, step, false),
        info: status(base, 0x0090ff, step, false),
        purple: status(base, 0x8e4ec6, step, false),
        overlay: mono(false, 0.4),
        shadow_layer: mono(false, if dark { 0.3 } else { 0.04 }),
        shadow_ring: rim(if dark { 1.9 } else { 1.15 * 1.09 }),
        shadow_ring_thin: rim(if dark { 3. } else { 2.25 * 1.09 }),
        shadow_ring_strong: solid,
        neutral_fill: [border, solid, strong],
        danger_muted: danger.muted,
        warning_muted: warning.muted,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToneColors {
    pub subtle: Rgba,
    pub subtle_hover: Rgba,
    pub subtle_active: Rgba,
    pub solid: Rgba,
    pub solid_strong: Rgba,
    pub text: Rgba,
    pub text_strong: Rgba,
    pub on_solid: Rgba,
    pub border: Rgba,
    pub ring_subtle: Rgba,
    pub ring: Rgba,
    pub muted: Rgba,
    pub border_strong: Rgba,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Fixed ink for medium-lightness preview swatches and spectrum handles.
    pub preview_ink: Rgba,
    pub dark: bool,
    pub layer: [Rgba; 4],
    pub tint_subtle: Rgba,
    pub tint: Rgba,
    pub tint_strong: Rgba,
    pub tint_subtle_solid: Rgba,
    pub tint_solid: Rgba,
    pub tint_strong_solid: Rgba,
    pub fg_strong: Rgba,
    pub fg: Rgba,
    pub fg_subtle: Rgba,
    pub fg_weak: Rgba,
    pub border_subtle: Rgba,
    pub border: Rgba,
    pub ring_subtle: Rgba,
    pub ring: Rgba,
    pub ring_strong: Rgba,
    pub primary: Rgba,
    pub primary_strong: Rgba,
    pub on_primary: Rgba,
    pub accent: ToneColors,
    pub danger: ToneColors,
    pub success: ToneColors,
    pub warning: ToneColors,
    pub info: ToneColors,
    pub purple: ToneColors,
    pub overlay: Rgba,
    pub shadow_layer: Rgba,
    pub shadow_ring: Rgba,
    pub shadow_ring_strong: Rgba,
    pub border_strong: Rgba,
    pub neutral_fill: [Rgba; 3],
    pub danger_muted: Rgba,
    pub warning_muted: Rgba,
    pub attention: ToneColors,
    pub inverse: [Rgba; 3],
    pub focus: Rgba,
    pub focus_subtle: Rgba,
    pub surface_hover: Rgba,
    pub surface_pressed: Rgba,
    pub shadow_ring_thin: Rgba,
}
