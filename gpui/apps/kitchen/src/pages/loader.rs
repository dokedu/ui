use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "loader",
    title: "Loader",
    group: Group::Feedback,
    description: "A loading indicator in a text color. Spinner is its only shape so far.",
    build: |_, cx| cx.new(|_| LoaderPage).into(),
};

pub struct LoaderPage;

impl Render for LoaderPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("Sizes").children(Size::CONTROLS.map(|size| Loader::new().size(size))),
            Section::new("Colors")
                .description("It takes a text color.")
                .child(Loader::new().color(Fg::Weak))
                .child(Loader::new().color(Fg::Tone(Tone::Info)))
                .child(Loader::new().color(Fg::Tone(Tone::Danger))),
            Section::new("In context")
                .child(Button::new("loader-saving", "Saving").disabled(true).leading(Slot::Loader))
                .child(
                    Stack::row()
                        .gap(Space::S2)
                        .child(Loader::new().color(Fg::Subtle))
                        .child(Text::new("Loading members").color(Fg::Subtle)),
                ),
        ];
        page(&INFO, sections, window, cx)
    }
}
