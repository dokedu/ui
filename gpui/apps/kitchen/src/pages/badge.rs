use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "badge",
    title: "Badge",
    group: Group::Display,
    description: "A short status or count label.",
    build: |_, cx| cx.new(|_| BadgePage).into(),
};

pub struct BadgePage;

impl Render for BadgePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let variants =
            [(BadgeVariant::Soft, "Soft"), (BadgeVariant::Solid, "Solid"), (BadgeVariant::Outline, "Outline")];
        let mut sections: Vec<Section> = variants
            .map(|(variant, title)| {
                Section::new(title).children(Tone::ALL.map(|tone| Badge::new(tone.name()).variant(variant).tone(tone)))
            })
            .into_iter()
            .collect();
        sections.insert(0, Section::example().child(Badge::new("Team")));
        sections.push(
            Section::new("With an icon")
                .child(Badge::new("Active").tone(Tone::Success).leading(Icon::Check))
                .child(Badge::new("Expiring").tone(Tone::Warning).variant(BadgeVariant::Outline).leading(Icon::Warning))
                .child(Badge::new("Team").leading(Icon::Users)),
        );
        page(&INFO, sections, window, cx)
    }
}
