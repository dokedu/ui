use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "separator",
    title: "Separator",
    group: Group::Display,
    description: "A dividing line between groups of content.",
    build: |_, cx| cx.new(|_| SeparatorPage).into(),
};

pub struct SeparatorPage;

impl Render for SeparatorPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("Horizontal").child(
                Stack::column()
                    .w_full()
                    .gap(Space::S3)
                    .child(Text::new("Workspace"))
                    .child(Separator::horizontal())
                    .child(Text::new("Team")),
            ),
            Section::new("Vertical").child(
                Stack::row()
                    .h(px(20.))
                    .gap(Space::S3)
                    .align(Align::Stretch)
                    .child(Text::new("Members"))
                    .child(Separator::vertical())
                    .child(Text::new("Billing"))
                    .child(Separator::vertical())
                    .child(Text::new("Settings")),
            ),
            Section::new("With a label").child(
                Stack::column()
                    .w(px(256.))
                    .gap(Space::S3)
                    .child(Button::new("sep-email", "Continue with email").spread())
                    .child(Separator::horizontal().label("or"))
                    .child(Button::new("sep-link", "Continue with a link").spread()),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
