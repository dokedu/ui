use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

pub const INFO: PageInfo = PageInfo {
    slug: "tone-icon",
    title: "Tone icon",
    group: Group::Display,
    description: "An icon on a small square in a tone.",
    build: |_, cx| cx.new(|_| ToneIconPage).into(),
};

struct ToneIconPage;

impl Render for ToneIconPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sections = vec![
            Section::example()
                .child(ToneIcon::new(Icon::Check).tone(Tone::Success))
                .child(ToneIcon::new(Icon::Close).tone(Tone::Danger))
                .child(ToneIcon::new(Icon::Warning).tone(Tone::Warning))
                .child(ToneIcon::new(Icon::Info).tone(Tone::Info)),
        ];
        for (title, variant) in
            [("Solid", ToneIconVariant::Solid), ("Soft", ToneIconVariant::Soft), ("Outline", ToneIconVariant::Outline)]
        {
            sections.push(
                Section::new(title)
                    .children(Tone::ALL.map(|tone| ToneIcon::new(Icon::Users).tone(tone).variant(variant))),
            );
        }
        let inbox = || ToneIcon::new(Icon::Inbox).tone(Tone::Info).variant(ToneIconVariant::Soft);
        sections.push(
            Section::new("Sizes")
                .child(inbox())
                .child(inbox().size(ToneIconSize::Lg))
                .child(ToneIcon::new(Icon::Inbox).variant(ToneIconVariant::Outline).size(ToneIconSize::Lg)),
        );
        page(&INFO, sections, window, cx)
    }
}
