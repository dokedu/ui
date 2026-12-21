use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "kbd",
    title: "Kbd",
    group: Group::Display,
    description: "Keycaps for a keyboard shortcut.",
    build: |_, cx| cx.new(|_| KbdPage).into(),
};

pub struct KbdPage;

impl Render for KbdPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("Keys")
                .description("mod is ⌘ on Apple devices and Ctrl elsewhere.")
                .child(Kbd::new(["mod", "k"]))
                .child(Kbd::new(["shift", "alt", "n"]))
                .child(Kbd::new(["ctrl", "enter"]))
                .child(Kbd::new(["esc"]))
                .child(Kbd::new(["up", "down"])),
            Section::new("Slot").child(Kbd::text("/")).child(Kbd::text("?")),
            Section::new("Sizes").child(Kbd::new(["mod", "s"])).child(Kbd::new(["mod", "s"]).size(Size::Sm)),
            Section::new("In context")
                .child(Button::new("kbd-search", "Search").trailing(Kbd::new(["mod", "k"]).size(Size::Sm)))
                .child(
                    Stack::row()
                        .gap(Space::S1)
                        .child(Text::new("Press").color(Fg::Subtle))
                        .child(Kbd::text("?"))
                        .child(Text::new("to see all shortcuts.").color(Fg::Subtle)),
                ),
        ];
        page(&INFO, sections, window, cx)
    }
}
