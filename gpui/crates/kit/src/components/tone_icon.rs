//! A decorative glyph on a square, paired with a label or message.
//! ```ignore
//! ToneIcon::new(Icon::Check).tone(Tone::Success)
//! ```
use super::icon::{ICON_SIZE, Icon, icon_svg};
use crate::{
    theme::colors,
    tokens::{Material, Radius, Tone},
};
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Styled, Window,
    base::TestSupportExt as _, div, px,
};

#[derive(Clone, Copy, Default)]
pub enum ToneIconVariant {
    #[default]
    Solid,
    Soft,
    Outline,
}

#[derive(Clone, Copy, Default)]
pub enum ToneIconSize {
    #[default]
    Sm,
    Lg,
}

#[derive(IntoElement)]
pub struct ToneIcon {
    icon: Icon,
    tone: Tone,
    variant: ToneIconVariant,
    size: ToneIconSize,
    layout: LayoutStyle,
    id: Option<ElementId>,
}

impl ToneIcon {
    pub fn new(icon: Icon) -> Self {
        Self {
            icon,
            tone: Tone::Neutral,
            variant: ToneIconVariant::Solid,
            size: ToneIconSize::Sm,
            layout: LayoutStyle::default(),
            id: None,
        }
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn variant(mut self, variant: ToneIconVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn size(mut self, size: ToneIconSize) -> Self {
        self.size = size;
        self
    }
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Layout for ToneIcon {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for ToneIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let t = c.tone(self.tone);
        let (side, glyph, radius) = match self.size {
            ToneIconSize::Sm => (px(22.), ICON_SIZE, Radius::Md.px()),
            ToneIconSize::Lg => (px(40.), px(20.), Radius::Lg.px()),
        };
        let tile = div().flex().flex_none().items_center().justify_center().size(side).rounded(radius);
        let ink = if self.tone == Tone::Purple { t.text_strong } else { t.text };
        let (tile, ink) = match self.variant {
            ToneIconVariant::Solid => (tile.bg(t.solid), t.on_solid),
            ToneIconVariant::Soft if self.tone == Tone::Neutral => (tile.bg(c.tint), c.fg_strong),
            ToneIconVariant::Soft => (tile.bg(t.subtle), ink),
            ToneIconVariant::Outline => (
                tile.relative()
                    .bg(c.layer[2])
                    .shadow(c.material_shadows(Material::Small))
                    .child(c.material_edge(radius, None)),
                if self.tone == Tone::Neutral { c.fg_subtle } else { ink },
            ),
        };
        let tile = tile.child(icon_svg(self.icon.path(), ink).size(glyph));
        match self.id {
            Some(id) => self.layout.apply(tile.id(id).test_support()).into_any_element(),
            None => self.layout.apply(tile).into_any_element(),
        }
    }
}
