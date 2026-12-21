use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "scroll-area",
    title: "Scroll area",
    group: Group::Display,
    description: "Thin overlay scrollbars that look the same on every OS.",
    build: |_, cx| cx.new(|_| ScrollAreaPage).into(),
};

pub struct ScrollAreaPage;

fn members() -> impl Iterator<Item = String> {
    (1..=30).map(|n| format!("Member {n}"))
}

/// Scroll areas sit on the content layer, like the panel around them.
fn frame(area: ScrollArea) -> Surface {
    Surface::layer(Layer::L1).radius(Radius::Lg).child(area)
}

impl Render for ScrollAreaPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list =
            || Stack::column().p(Space::S2).children(members().map(|m| Text::new(m).mx(Space::S2).my(Space::S1)));
        let tile = |m: String| {
            Surface::tint()
                .radius(Radius::Lg)
                .w(px(112.))
                .h(px(64.))
                .flex_shrink_0()
                .align(Align::Center)
                .justify(Justify::Center)
                .child(Text::new(m))
        };
        let sections = vec![
            Section::new("Vertical, type: hover")
                .child(frame(ScrollArea::new("hover").h(px(192.)).w(px(256.)).child(list()))),
            Section::new("Vertical, type: always")
                .child(frame(ScrollArea::new("always").always().h(px(192.)).w(px(256.)).child(list()))),
            Section::new("Horizontal").child(frame(
                ScrollArea::new("horizontal")
                    .horizontal()
                    .w(px(320.))
                    .child(Stack::row().gap(Space::S2).p(Space::S3).pb(Space::S4).children(members().map(tile))),
            )),
            Section::new("Both directions").child(frame(
                ScrollArea::new("both").both().always().h(px(192.)).w(px(320.)).child(
                    Stack::column().gap(Space::S2).p(Space::S3).w(px(640.)).children((0..8).map(|row| {
                        Stack::row().gap(Space::S2).children((1..=4).map(move |col| {
                            Surface::tint()
                                .radius(Radius::Lg)
                                .p(Space::S3)
                                .flex_1()
                                .child(Text::new(format!("Member {}", row * 4 + col)))
                        }))
                    })),
                ),
            )),
        ];
        page(&INFO, sections, window, cx)
    }
}
