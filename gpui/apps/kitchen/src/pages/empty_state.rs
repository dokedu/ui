use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "empty-state",
    title: "Empty state",
    group: Group::Feedback,
    description: "What a list or page shows when there's nothing in it yet.",
    build: |_, cx| cx.new(|_| EmptyStatePage).into(),
};

pub struct EmptyStatePage;

impl Render for EmptyStatePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("Centered").child(
                EmptyState::new("No messages")
                    .icon(Icon::Inbox)
                    .description("New messages to this workspace show up here.")
                    .action(Button::new("empty-compose", "Compose").variant(Variant::Solid).leading(Icon::Plus))
                    .action(Button::new("empty-learn", "Learn more")),
            ),
            Section::new("Start aligned").child(
                EmptyState::new("No team members")
                    .align_start()
                    .icon(Icon::Users)
                    .description("Invite people to work together in this organization.")
                    .action(Button::new("empty-invite", "Invite people")),
            ),
            Section::new("Text only").child(EmptyState::new("Nothing found").description("Try another search term.")),
        ];
        page(&INFO, sections, window, cx)
    }
}
