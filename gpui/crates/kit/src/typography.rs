//! Application-wide UI typography. The body size changes the small text token
//! and control labels together, independently of spacing, hit areas and icons.
use gpui_kit::{Pixels, Styled, px};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum UiFont {
    #[default]
    Inter,
    System,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum BodySize {
    Compact,
    #[default]
    Standard,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Typography {
    pub font: UiFont,
    pub body: BodySize,
}

impl Typography {
    /// Match native desktop controls, including AppKit's standard text fields.
    pub const NATIVE: Self = Self { font: UiFont::System, body: BodySize::Compact };

    pub fn body_size(self) -> Pixels {
        match self.body {
            BodySize::Compact => px(13.),
            BodySize::Standard => px(14.),
        }
    }

    pub(crate) fn family(self) -> &'static str {
        match self.font {
            UiFont::Inter => "Inter",
            UiFont::System => ".SystemUIFont",
        }
    }
}

pub(crate) trait BodyText: Styled + Sized {
    fn body_text(self, typography: Typography) -> Self {
        self.font_family(typography.family()).text_size(typography.body_size())
    }
}
impl<T: Styled> BodyText for T {}
