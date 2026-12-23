//! A short status, count or category label.
//!
//! ```ignore
//! Badge::new("Beta").tone(Tone::Info)
//! Badge::new("3").variant(BadgeVariant::Solid).tone(Tone::Danger)
//! Badge::new("Expiring").variant(BadgeVariant::Outline).tone(Tone::Warning).leading(Icon::Warning)
//! Badge::new("Team").size(Size::Sm)
//! Badge::new("UI").variant(BadgeVariant::Tag)    // a quiet label next to a name, like an app's "UI" tag
//! ```

use foundation::{Layout, LayoutStyle, edge};
use gpui_kit::{App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled, Window, div, px, svg};

use crate::components::icon::Icon;
use crate::theme::colors;
use crate::tokens::{Radius, Size, Tone};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeVariant {
    #[default]
    Soft,
    Solid,
    /// A 1px border in the tone's color, no fill.
    Outline,
    /// A quiet label next to a name or title: a 6px-radius rectangle in the translucent tint with subtle,
    /// regular-weight text (Dokedu's `rounded-md bg-tint px-1.5 py-0.5 text-xs text-neutral-subtle`). It ignores
    /// the tone.
    Tag,
}

impl BadgeVariant {
    /// The toned variants; `Tag` is separate because it has no tone.
    pub const ALL: [BadgeVariant; 3] = [BadgeVariant::Soft, BadgeVariant::Solid, BadgeVariant::Outline];

    pub fn name(self) -> &'static str {
        match self {
            BadgeVariant::Soft => "soft",
            BadgeVariant::Solid => "solid",
            BadgeVariant::Outline => "outline",
            BadgeVariant::Tag => "tag",
        }
    }
}

#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    tone: Tone,
    variant: BadgeVariant,
    size: Size,
    leading: Option<Icon>,
    layout: LayoutStyle,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            tone: Tone::Neutral,
            variant: BadgeVariant::Soft,
            size: Size::Md,
            leading: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
    /// `Md` is 20px tall, `Sm` 16px.
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Lg => Size::Md,
            Size::Inline => Size::Sm,
            other => other,
        };
        self
    }
    /// An icon before the label, sized to the badge.
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
}

impl Layout for Badge {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let t = c.tone(self.tone);
        let text = if matches!(self.tone, Tone::Purple | Tone::Neutral) { t.text_strong } else { t.text };
        let (height, pad, font, line, icon) = match self.size {
            Size::Sm => (px(16.), px(6.), px(10.), px(10.), px(10.)),
            _ => (px(20.), px(8.), px(12.), px(16.), px(12.)),
        };
        if self.variant == BadgeVariant::Tag {
            let (pad, font, line) = match self.size {
                Size::Sm => (px(4.), px(10.), px(12.)),
                _ => (px(6.), px(12.), px(16.)),
            };
            let mut el = div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(4.))
                .px(pad)
                .py(px(2.))
                .rounded(Radius::Md.px())
                .bg(c.tint)
                .text_color(c.fg_subtle)
                .text_size(font)
                .line_height(line)
                .whitespace_nowrap();
            if let Some(i) = self.leading {
                el = el.child(svg().path(i.path()).size(font).flex_none().text_color(c.fg_subtle));
            }
            return self.layout.apply(el.child(crate::components::wrapped_text::label(self.label, false)));
        }
        // A CSS border adds to the width; the edge here is drawn inside, so outline badges get its 1px as padding
        let pad = if self.variant == BadgeVariant::Outline { pad + px(1.) } else { pad };
        let el = div()
            .h(height)
            .px(pad)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .rounded(Radius::Full.px())
            .text_size(font)
            .line_height(line)
            .font_weight(gpui_kit::FontWeight::MEDIUM)
            .whitespace_nowrap();
        let (el, fg) = match self.variant {
            BadgeVariant::Soft => (el.bg(t.subtle), text),
            BadgeVariant::Solid => (el.bg(t.solid), t.on_solid),
            BadgeVariant::Outline | BadgeVariant::Tag => (el.shadow(vec![edge(1., t.border)]), text),
        };
        let mut el = el.text_color(fg);
        if let Some(i) = self.leading {
            el = el.child(svg().path(i.path()).size(icon).flex_none().text_color(fg));
        }
        self.layout.apply(el.child(crate::components::wrapped_text::label(self.label, false)))
    }
}
