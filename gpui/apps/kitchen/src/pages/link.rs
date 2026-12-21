use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "link",
    title: "Link",
    group: Group::Actions,
    description: "A text link in the accent color. Takes its size from the text around it.",
    build: |_, cx| cx.new(|_| LinkPage).into(),
};

pub struct LinkPage;

impl Render for LinkPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("In running text").child(
                Stack::row()
                    .wrap()
                    .align(Align::Baseline)
                    .child(Text::new("Invite people from the\u{a0}").color(Fg::Subtle))
                    .child(Link::new("link-members", "members page"))
                    .child(Text::new(", or read\u{a0}").color(Fg::Subtle))
                    .child(Link::new("link-roles", "how roles work").trailing(Icon::Link))
                    .child(Text::new("\u{a0}first.").color(Fg::Subtle)),
            ),
            Section::new("Sizes")
                .child(Link::new("link-xs", "Extra small").size(TextSize::Xs))
                .child(Link::new("link-sm", "Small"))
                .child(Link::new("link-base", "Base").size(TextSize::Base)),
            Section::new("Icons").child(Link::new("link-back", "Back to workspace").leading(Icon::ArrowLeft)),
        ];
        page(&INFO, sections, window, cx)
    }
}
