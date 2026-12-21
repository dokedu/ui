use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "pagination",
    title: "Pagination",
    group: Group::Navigation,
    description: "Page numbers with previous and next. Pages start at 1.",
    build: |_, cx| cx.new(|_| PaginationPage { many: 4, few: 1, small: 4 }).into(),
};

pub struct PaginationPage {
    many: usize,
    few: usize,
    small: usize,
}

impl Render for PaginationPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("Many pages").child(Pagination::new("many").total(240).page(self.many).on_change(
                cx.listener(|this, page: &usize, _, cx| {
                    this.many = *page;
                    cx.notify();
                }),
            )),
            Section::new("Few pages").child(Pagination::new("few").total(30).page(self.few).on_change(cx.listener(
                |this, page: &usize, _, cx| {
                    this.few = *page;
                    cx.notify();
                },
            ))),
            Section::new("Small").child(
                Pagination::new("small").total(240).size(Size::Sm).sibling_count(0).page(self.small).on_change(
                    cx.listener(|this, page: &usize, _, cx| {
                        this.small = *page;
                        cx.notify();
                    }),
                ),
            ),
            Section::new("Disabled").child(Pagination::new("disabled").total(100).page(3).disabled(true)),
        ];
        page(&INFO, sections, window, cx)
    }
}
