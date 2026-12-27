use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "segmented",
    title: "Segmented",
    group: Group::Actions,
    description: "Picks exactly one of a few options.",
    build: |_, cx| cx.new(|_| SegmentedPage { period: [1; 5], view: 0, icon_view: 0 }).into(),
};

pub struct SegmentedPage {
    period: [usize; 5],
    view: usize,
    icon_view: usize,
}

impl Render for SegmentedPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let period = |s: usize, size| {
            Segmented::new(SharedString::from(format!("period-{s}")))
                .size(size)
                .item(SegmentedItem::label("Day"))
                .item(SegmentedItem::label("Week"))
                .item(SegmentedItem::label("Month"))
                .selected(self.period[s])
                .on_change(cx.listener(move |this, ix: &usize, _, cx| {
                    this.period[s] = *ix;
                    cx.notify();
                }))
        };
        let mut sections = vec![Section::example().child(period(0, Size::Md))];
        for (s, size, title) in [(1, Size::Md, "Medium"), (2, Size::Sm, "Small")] {
            sections.push(Section::new(title).child(period(s, size).item(SegmentedItem::label("Year").disabled(true))));
        }
        sections.push(
            Section::new("Without animation").child(
                Stack::column().align(Align::Center).gap(Space::S3).children(
                    [(3, Size::Md), (4, Size::Sm)]
                        .map(|(s, size)| period(s, size).animated(false).item(SegmentedItem::label("Quarter"))),
                ),
            ),
        );
        sections.push(
            Section::new("Icons")
                .child(
                    Segmented::new("view")
                        .item(SegmentedItem::label("List").leading(Icon::Inbox))
                        .item(SegmentedItem::label("People").leading(Icon::Users))
                        .selected(self.view)
                        .on_change(cx.listener(|this, ix: &usize, _, cx| {
                            this.view = *ix;
                            cx.notify();
                        })),
                )
                .child(
                    Segmented::new("icon-view")
                        .size(Size::Sm)
                        .item(SegmentedItem::icon(Icon::Inbox, "List"))
                        .item(SegmentedItem::icon(Icon::Users, "People"))
                        .selected(self.icon_view)
                        .on_change(cx.listener(|this, ix: &usize, _, cx| {
                            this.icon_view = *ix;
                            cx.notify();
                        })),
                ),
        );
        sections.push(
            Section::new("Disabled").child(
                Segmented::new("disabled")
                    .disabled(true)
                    .item(SegmentedItem::label("Day"))
                    .item(SegmentedItem::label("Week"))
                    .selected(1),
            ),
        );
        page(&INFO, sections, window, cx)
    }
}
