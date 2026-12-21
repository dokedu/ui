use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px, relative};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "skeleton",
    title: "Skeleton",
    group: Group::Feedback,
    description: "Placeholder shapes while content loads. Size them with Layout.",
    build: |_, cx| cx.new(|_| SkeletonPage).into(),
};

pub struct SkeletonPage;

impl Render for SkeletonPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("Shapes")
                .child(Skeleton::block().w(px(96.)).h(px(64.)))
                .child(Skeleton::text().w(px(160.)))
                .child(Skeleton::circle().w(px(32.))),
            Section::new("A list").description("Rows of placeholders standing in for members.").child(
                Stack::column().w_full().gap(Space::S4).children((0..3).map(|_| {
                    Stack::row().gap(Space::S3).child(Skeleton::circle().w(px(32.))).child(
                        Stack::column()
                            .flex_1()
                            .gap(Space::S2)
                            .child(Skeleton::text().w(relative(1. / 3.)))
                            .child(Skeleton::text().w(relative(2. / 3.))),
                    )
                })),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
