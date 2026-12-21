use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "hover",
    title: "Hover",
    group: Group::Actions,
    description: "A hover surface for custom rows and tiles: hover and focus appear instantly; pressing and releasing animate a subtle inset.",
    build: |_, cx| cx.new(|_| HoverPage { selected: "design" }).into(),
};

pub struct HoverPage {
    selected: &'static str,
}

const TEAMS: [(&str, &str, usize); 3] =
    [("design", "Design", 6), ("research", "Research", 3), ("support", "Support", 12)];

impl Render for HoverPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = Stack::column().w(px(288.)).children(TEAMS.map(|(key, name, members)| {
            Hover::new(SharedString::from(format!("hover-{key}")))
                .full_width()
                .active(self.selected == key)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected = key;
                    cx.notify();
                }))
                .child(
                    Stack::row()
                        .w_full()
                        .gap(Space::S2)
                        .px(Space::S2_5)
                        .py(Space::S1_5)
                        .child(Text::new(name).color(Fg::Strong).flex_1())
                        .child(Text::new(members.to_string()).size(TextSize::Xs).color(Fg::Weak)),
                )
        }));
        let sections = vec![
            Section::new("Rows")
                .description("Hover, press, or tab through. The selected row stays active.")
                .child(rows),
            Section::new("Tiles").children([Icon::Inbox, Icon::Users, Icon::Settings].into_iter().enumerate().map(
                |(ix, icon)| {
                    Hover::new(SharedString::from(format!("hover-tile-{ix}"))).radius(Radius::Xl).child(
                        Stack::row()
                            .w(px(64.))
                            .h(px(64.))
                            .justify(Justify::Center)
                            .child(icon.color(Fg::Subtle).w(px(20.)).h(px(20.))),
                    )
                },
            )),
            Section::new("Backgrounds")
                .child(
                    Hover::new("hover-accent")
                        .tone(Tone::Info)
                        .child(Text::new("Accent").color(Fg::Tone(Tone::Info)).mx(Space::S3).my(Space::S1_5)),
                )
                .child(
                    Hover::new("hover-danger")
                        .tone(Tone::Danger)
                        .child(Text::new("Danger").color(Fg::Tone(Tone::Danger)).mx(Space::S3).my(Space::S1_5)),
                )
                .child(
                    Hover::new("hover-flat")
                        .pressable(false)
                        .child(Text::new("Not pressable").color(Fg::Strong).mx(Space::S3).my(Space::S1_5)),
                ),
        ];
        page(&INFO, sections, window, cx)
    }
}
