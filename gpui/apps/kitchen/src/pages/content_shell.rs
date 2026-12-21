use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "content-shell",
    title: "Content shell",
    group: Group::Display,
    description: "The page area next to a sidebar: a raised panel with a fixed header and a body that scrolls on its own.",
    build: |_, cx| cx.new(|_| ContentShellPage { selected: "inbox".into() }).into(),
};

pub struct ContentShellPage {
    selected: SharedString,
}

impl Render for ContentShellPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = if self.selected.as_ref() == "members" { "Members" } else { "Inbox" };
        let demo = Surface::layer(Layer::L0)
            .outlined()
            .radius(Radius::Xl)
            .row()
            .align(Align::Stretch)
            .w_full()
            .h(px(384.))
            .child(
                Sidebar::new("shell-sidebar")
                    .w(px(192.))
                    .radius(Radius::Xl)
                    .group(
                        SidebarGroup::new("shell-links")
                            .link(SidebarLink::new("inbox", "Inbox").leading(Icon::Inbox))
                            .link(SidebarLink::new("members", "Members").leading(Icon::Users)),
                    )
                    .selected(self.selected.clone())
                    .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                        this.selected = key.clone();
                        cx.notify();
                    })),
            )
            .child(
                ContentShell::new("shell")
                    .radius(Radius::Xl)
                    .header(Text::new(title).weight(Weight::Medium).color(Fg::Strong).flex_1())
                    .header(Button::new("shell-new", "New").size(Size::Sm).variant(Variant::Solid))
                    .child(Stack::column().p(Space::S4).gap(Space::S3).children((1..=20).map(|n| {
                        Text::new(format!("Row {n}: the body scrolls; the header stays put.")).color(Fg::Subtle)
                    }))),
            );
        let sections = vec![Section::new("With a sidebar").child(demo)];
        page(&INFO, sections, window, cx)
    }
}
