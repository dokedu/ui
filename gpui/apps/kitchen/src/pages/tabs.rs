use dokedu_ui::prelude::*;
use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window,
    prelude::FluentBuilder as _,
};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "tabs",
    title: "Tabs",
    group: Group::Navigation,
    description: "Switches between panels in place. Line sits on a page; pill fits a toolbar or card.",
    build: |_, cx| cx.new(|_| TabsPage::default()).into(),
};

#[derive(Default)]
pub struct TabsPage {
    /// Selected tab per variant section, then per size section ([md line, md pill, sm line, sm pill]).
    variants: [usize; 2],
    sizes: [usize; 4],
}

const PANELS: [&str; 3] =
    ["Everyone in the workspace.", "Invitations waiting for an answer.", "Name, icon and defaults."];

impl Render for TabsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sections: Vec<Section> = TabsVariant::ALL
            .iter()
            .enumerate()
            .map(|(v, &variant)| {
                Section::new(match variant {
                    TabsVariant::Line => "Variant: line",
                    TabsVariant::Pill => "Variant: pill",
                })
                .child(
                    Stack::column()
                        .w_full()
                        .gap(Space::S3)
                        .child(
                            Stack::row().align(Align::Stretch).child(
                                Tabs::new(SharedString::from(format!("tabs-{}", variant.name())))
                                    .variant(variant)
                                    .tab(TabItem::new("Members").leading(Icon::Users))
                                    .tab(TabItem::new("Invites").trailing("3"))
                                    .tab(TabItem::new("Settings"))
                                    .tab(TabItem::new("Billing").disabled(true))
                                    .selected(self.variants[v])
                                    .on_change(cx.listener(move |this, ix: &usize, _, cx| {
                                        this.variants[v] = *ix;
                                        cx.notify();
                                    }))
                                    .when(variant == TabsVariant::Line, |t| t.flex_1()),
                            ),
                        )
                        .child(Text::new(PANELS[self.variants[v].min(2)]).color(Fg::Subtle)),
                )
            })
            .collect();

        let mut sizes = Section::new("Sizes");
        for (s, size) in [Size::Md, Size::Sm].into_iter().enumerate() {
            let mut column = Stack::column().w_full().gap(Space::S3);
            for (v, variant) in TabsVariant::ALL.into_iter().enumerate() {
                let slot = s * 2 + v;
                column = column.child(
                    Stack::row().align(Align::Stretch).child(
                        Tabs::new(SharedString::from(format!("tabs-{}-{}", size.name(), variant.name())))
                            .variant(variant)
                            .size(size)
                            .tab(TabItem::new("Members"))
                            .tab(TabItem::new("Invites"))
                            .tab(TabItem::new("Settings"))
                            .selected(self.sizes[slot])
                            .on_change(cx.listener(move |this, ix: &usize, _, cx| {
                                this.sizes[slot] = *ix;
                                cx.notify();
                            }))
                            .when(variant == TabsVariant::Line, |t| t.flex_1()),
                    ),
                );
            }
            sizes = sizes.child(column);
        }
        sections.push(sizes);
        page(&INFO, sections, window, cx)
    }
}
