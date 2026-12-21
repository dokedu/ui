use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "pill",
    title: "Pill",
    group: Group::Actions,
    description: "The shared look of d-tabs' pill variant and d-segmented. An internal building block; apps use those two.",
    build: |_, cx| cx.new(|_| PillPage { selected: [0, 0] }).into(),
};

pub struct PillPage {
    selected: [usize; 2],
}

impl Render for PillPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = [Size::Md, Size::Sm]
            .into_iter()
            .enumerate()
            .map(|(s, size)| {
                Section::new(if size == Size::Md { "Size: md" } else { "Size: sm" }).child(
                    Pill::new(SharedString::from(format!("pill-{}", size.name())))
                        .size(size)
                        .item(PillItem::new("Selected").leading(Icon::Inbox))
                        .item(PillItem::new("Item").trailing("3"))
                        .item(PillItem::new("Disabled").disabled(true))
                        .item(PillItem::icon(Icon::Users, "People"))
                        .selected(self.selected[s])
                        .on_change(cx.listener(move |this, ix: &usize, _, cx| {
                            this.selected[s] = *ix;
                            cx.notify();
                        })),
                )
            })
            .collect();
        page(&INFO, sections, window, cx)
    }
}
