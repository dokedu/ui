use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window};

use crate::scaffold::{Group, Navigator, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "overview",
    title: "Overview",
    group: Group::GettingStarted,
    description: "Explore Dokedu UI components and design tokens for native Rust apps.",
    build: |_, cx| cx.new(|_| OverviewPage).into(),
};

pub struct OverviewPage;

impl Render for OverviewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pages = super::ordered();
        let components =
            pages.iter().filter(|p| !matches!(p.group, Group::Foundations | Group::GettingStarted)).count();
        let mut sections = vec![
            Section::intro().child(
                Stack::row()
                    .gap(Space::S3)
                    .child(
                        Surface::tint()
                            .px(Space::S2)
                            .py(Space::S1)
                            .child(Text::new(format!("{components} components")).tabular().color(Fg::Subtle)),
                    )
                    .child(Text::new("Rust · GPUI · gpui-base").color(Fg::Subtle)),
            ),
        ];
        for group in Group::ALL.into_iter().filter(|g| *g != Group::GettingStarted) {
            let tiles: Vec<_> = pages.iter().filter(|p| p.group == group).copied().collect();
            let rows = tiles.chunks(2).map(|pair| {
                let mut row = Stack::row().gap(Space::S2).align(Align::Stretch);
                for page in pair {
                    let slug = page.slug;
                    row = row.child(
                        Hover::new(SharedString::from(format!("overview-{slug}")))
                            .radius(Radius::Lg)
                            .full_width()
                            .flex_1()
                            .on_click(move |_, _, cx| {
                                if let Some(kitchen) = cx.try_global::<Navigator>().map(|n| n.0.clone()) {
                                    _ = kitchen.update(cx, |kitchen, cx| kitchen.go_to(slug, cx));
                                }
                            })
                            .child(
                                Surface::clear()
                                    .w_full()
                                    .outlined()
                                    .radius(Radius::Lg)
                                    .row()
                                    .justify(Justify::Between)
                                    .p(Space::S4)
                                    .child(Text::new(page.title).color(Fg::Strong))
                                    .child(Chevron::new(ChevronDirection::Right).color(Fg::Weak)),
                            ),
                    );
                }
                if pair.len() == 1 {
                    row = row.child(Stack::row().flex_1());
                }
                row
            });
            sections.push(Section::new(group.title()).plain().child(Stack::column().gap(Space::S2).children(rows)));
        }
        page(&INFO, sections, window, cx)
    }
}
