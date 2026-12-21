use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "segmented",
    title: "Segmented",
    group: Group::Actions,
    description: "Picks exactly one of a few options; the choice can't be cleared.",
    build: |_, cx| cx.new(|_| SegmentedPage { period: [1, 1], view: 0, icon_view: 0 }).into(),
};

pub struct SegmentedPage {
    period: [usize; 2],
    view: usize,
    icon_view: usize,
}

impl Render for SegmentedPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sections: Vec<Section> = [Size::Md, Size::Sm]
            .into_iter()
            .enumerate()
            .map(|(s, size)| {
                Section::new(if size == Size::Md { "Size: md" } else { "Size: sm" }).child(
                    Segmented::new(SharedString::from(format!("period-{}", size.name())))
                        .size(size)
                        .item(SegmentedItem::label("Day"))
                        .item(SegmentedItem::label("Week"))
                        .item(SegmentedItem::label("Month"))
                        .item(SegmentedItem::label("Year").disabled(true))
                        .selected(self.period[s])
                        .on_change(cx.listener(move |this, ix: &usize, _, cx| {
                            this.period[s] = *ix;
                            cx.notify();
                        })),
                )
            })
            .collect();
        sections.push(
            Section::new("Icons")
                .description("Icon-only items are square and need an aria-label.")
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
