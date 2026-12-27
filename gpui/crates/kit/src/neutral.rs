use gpui_kit::Hsla as Color;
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
        let gray = foundation::hex(if dark { 0x909090ff } else { 0x828282ff });
        if let Self::Hue(h) = self {
            // Interpolate the same display colors as the spectrum. Near the
            // sRGB boundary hard gamut clipping makes individual channels race.
            let stop = |a: u16| foundation::retint(gray, f32::from(a % 360), 0.120 * 1.24);
            let start = (h % 360) / 15 * 15;
            return stop(start).blend(stop((start + 15) % 360).opacity(f32::from(h % 15) / 15.));
        }
        self.tint().map_or(gray, |(h, c)| foundation::retint(gray, h, c * 1.24))
    }
    pub const DEFAULT_STRENGTH: u8 = 20;
    // Preserve Fold's existing hue choices as background seeds only.
    pub fn theme(self, dark: bool) -> dokedu_theme::ThemeColors {
        self.tinted_theme(dark, Self::DEFAULT_STRENGTH)
    }
    /// Scale only the background seed. Near white and black, make room for
    /// stronger chroma before gamut mapping or the upper range looks identical.
    pub fn tinted_theme(self, dark: bool, strength: u8) -> dokedu_theme::ThemeColors {
        let (mut theme, rgb) = self.tint_seed(dark, strength);
        if let Some(rgb) = rgb {
            theme.background = u32::from_be_bytes([0., rgb.r, rgb.g, rgb.b].map(|v| (v * 255.).round() as u8));
        }
        theme
    }
    pub(crate) fn tint_seed(self, dark: bool, strength: u8) -> (dokedu_theme::ThemeColors, Option<gpui_kit::Rgba>) {
        let defaults = dokedu_theme::ThemePair::default();
        let theme = if dark { defaults.dark } else { defaults.light };
        if strength == 0 {
            return (theme, None);
        }
        if let Some((h, c)) = self.tint() {
            let mut base = foundation::hex(theme.background << 8 | 255);
            let amount = f32::from(strength.min(100)) / 100.;
            let extra = ((amount - 0.2) / 0.8).max(0.);
            base.l += extra * if dark { 0.095 } else { -0.135 };
            let rgb: gpui_kit::Rgba =
                foundation::retint(base, h, c * if dark { 0.08 } else { 0.1 } * (amount / 0.2)).into();
            return (theme, Some(rgb));
        }
        (theme, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strength_preserves_hue_family_and_brightness() {
        for dark in [false, true] {
            let gray = Neutral::Gray.theme(dark);
            for n in Neutral::ALL.into_iter().skip(1).chain((0..360).map(Neutral::Hue)) {
                assert_eq!(n.tinted_theme(dark, 0), gray);
                assert_eq!(n.tinted_theme(dark, 20), n.theme(dark));
                let strong = n.tinted_theme(dark, 100);
                assert_eq!(strong.accent, gray.accent);
                assert_eq!(strong.generate()[0].dark, dark);
                let spread = |color: u32| {
                    let [_, r, g, b] = color.to_be_bytes();
                    r.max(g).max(b) - r.min(g).min(b)
                };
                assert!(spread(strong.background) > spread(n.theme(dark).background), "{n:?} {dark}");
            }
        }
    }
}
