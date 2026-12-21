use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "accordion",
    title: "Accordion",
    group: Group::Display,
    description: "Stacked sections that open in place.",
    build: |_, cx| {
        // `KITCHEN_OPEN=accordion` opens "Members" in the single accordion and every section in the multiple one,
        // for screenshots
        let page = if std::env::var("KITCHEN_OPEN").as_deref() == Ok("accordion") {
            AccordionPage {
                single: vec!["members".into()],
                multiple: vec!["general".into(), "members".into(), "notifications".into()],
            }
        } else {
            AccordionPage { single: vec!["general".into()], multiple: vec!["general".into()] }
        };
        cx.new(|_| page).into()
    },
};

pub struct AccordionPage {
    single: Vec<SharedString>,
    multiple: Vec<SharedString>,
}

impl Render for AccordionPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("Single").description("One section at a time; the open one can close again.").child(
                Accordion::new("single")
                    .w_full()
                    .max_w(px(448.))
                    .open(self.single.clone())
                    .on_change(cx.listener(|this, open: &Vec<SharedString>, _, cx| {
                        this.single = open.clone();
                        cx.notify();
                    }))
                    .item(
                        AccordionItem::new("general", "General")
                            .child(Text::new("The workspace name, icon and default language.").color(Fg::Subtle)),
                    )
                    .item(
                        AccordionItem::new("members", "Members")
                            .leading(Icon::Users)
                            .trailing("12")
                            .child(Text::new("Who can join and which role new members get.").color(Fg::Subtle)),
                    )
                    .item(
                        AccordionItem::new("danger", "Danger zone")
                            .disabled(true)
                            .child(Text::new("Delete the workspace.").color(Fg::Subtle)),
                    ),
            ),
            Section::new("Multiple").description("Any number open.").child(
                Accordion::new("multiple")
                    .w_full()
                    .max_w(px(448.))
                    .multiple()
                    .open(self.multiple.clone())
                    .on_change(cx.listener(|this, open: &Vec<SharedString>, _, cx| {
                        this.multiple = open.clone();
                        cx.notify();
                    }))
                    .children_items(),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}

trait Items {
    fn children_items(self) -> Self;
}

impl Items for Accordion {
    fn children_items(self) -> Self {
        [("general", "general"), ("members", "members"), ("notifications", "notifications")].into_iter().fold(
            self,
            |acc, (value, title)| {
                acc.item(
                    AccordionItem::new(value, title)
                        .child(Text::new(format!("Settings for {} in this workspace.", title)).color(Fg::Subtle)),
                )
            },
        )
    }
}
