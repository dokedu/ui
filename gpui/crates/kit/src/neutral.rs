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
        self.tint().map_or(gray, |(h, c)| foundation::retint(gray, h, c * 1.24))
    }
    // Preserve Fold's existing hue choices as background seeds only.
    pub fn theme(self, dark: bool) -> dokedu_theme::ThemeColors {
        let defaults = dokedu_theme::ThemePair::default();
        let mut theme = if dark { defaults.dark } else { defaults.light };
        if let Some((h, c)) = self.tint() {
            let base = foundation::hex(theme.background << 8 | 255);
            let rgb: gpui_kit::Rgba = foundation::retint(base, h, c * if dark { 0.08 } else { 0.1 }).into();
            theme.background = u32::from_be_bytes([0., rgb.r, rgb.g, rgb.b].map(|v| (v * 255.).round() as u8));
        }
        theme
    }
}
