use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "loader",
    title: "Loader",
    group: Group::Feedback,
    description: "A loading indicator in the current text color.",
    build: |_, cx| cx.new(|_| LoaderPage).into(),
};

pub struct LoaderPage;

impl Render for LoaderPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = [Fg::Weak, Fg::Tone(Tone::Info), Fg::Tone(Tone::Danger)];
        let sections = vec![
            Section::example().child(Loader::new()),
            Section::new("Variants").child(Loader::new()).child(Loader::grid()),
            Section::new("Sizes")
                .children(Size::CONTROLS.map(|size| Loader::new().size(size)))
                .children(Size::CONTROLS.map(|size| Loader::grid().size(size))),
            Section::new("Colors")
                .children(colors.map(|color| Loader::new().color(color)))
                .children(colors.map(|color| Loader::grid().color(color))),
            Section::new("In context")
                .child(Button::new("loader-saving", "Saving").disabled(true).leading(Slot::Loader))
                .child(
                    Stack::row()
                        .gap(Space::S2)
                        .child(Loader::new().color(Fg::Subtle))
                        .child(Text::new("Loading members").color(Fg::Subtle)),
                )
                .child(
                    Stack::row()
                        .gap(Space::S2)
                        .child(Loader::grid().size(Size::Sm).label("Running").color(Fg::Subtle))
                        .child(Text::new("Installing dependencies").color(Fg::Subtle)),
                ),
        ];
        page(&INFO, sections, window, cx)
    }
}
