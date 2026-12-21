use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "sidebar",
    title: "Sidebar",
    group: Group::Navigation,
    description: "The app's main navigation. Links follow the router; this page's link shows the active state.",
    build: |_, cx| cx.new(|_| SidebarPage { basic: "sidebar".into(), pages: "sidebar".into() }).into(),
};

pub struct SidebarPage {
    basic: SharedString,
    pages: SharedString,
}

impl Render for SidebarPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let basic = Sidebar::new("sidebar-basic")
            .bordered()
            .header(
                Button::new("sidebar-workspace", "Workspace")
                    .variant(Variant::Ghost)
                    .spread()
                    .leading(Icon::Globe)
                    .trailing(ChevronDirection::UpDown),
            )
            .group(
                SidebarGroup::new("sidebar-main")
                    .link(SidebarLink::new("home", "Home").leading(Icon::Inbox).count(12))
                    .link(SidebarLink::new("sidebar", "Sidebar").leading(Icon::Star))
                    .link(SidebarLink::new("members", "Members").leading(Icon::Users).indicator()),
            )
            .group(
                SidebarGroup::new("sidebar-teams")
                    .label("Teams")
                    .collapsible()
                    .link(SidebarLink::new("design", "Design").leading(Icon::Users))
                    .link(SidebarLink::new("engineering", "Engineering").leading(Icon::Users).count(3)),
            )
            .group(
                SidebarGroup::new("sidebar-projects")
                    .label("Projects")
                    .link(SidebarLink::new("no-icon", "Without an icon"))
                    .link(SidebarLink::new("custom-trailing", "Custom trailing").trailing(Icon::Paperclip)),
            )
            .footer_link(SidebarLink::new("settings", "Settings (forced active)").leading(Icon::Settings).active(true))
            .selected(self.basic.clone())
            .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                this.basic = key.clone();
                cx.notify();
            }));

        let pages = Sidebar::new("sidebar-pages")
            .bordered()
            .header(Button::new("sidebar-pages-workspace", "Workspace").variant(Variant::Ghost).spread())
            .group(
                SidebarGroup::new("sidebar-pages-list").label("Pages").links(
                    crate::pages::ordered()
                        .into_iter()
                        .filter(|p| p.slug != "overview")
                        .map(|p| SidebarLink::new(p.slug, p.title)),
                ),
            )
            .footer_link(SidebarLink::new("pages-settings", "Settings"))
            .selected(self.pages.clone())
            .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                this.pages = key.clone();
                cx.notify();
            }));

        let frame = |height: f32, sidebar: Sidebar| {
            Surface::layer(Layer::L0)
                .outlined()
                .radius(Radius::Lg)
                .h(px(height))
                .row()
                .align(Align::Stretch)
                .child(sidebar.radius(Radius::Lg))
        };
        let sections = vec![
            Section::new("Basic").child(frame(512., basic)),
            Section::new("Overflowing content")
                .description("The content scrolls between header and footer; the overlay scrollbar takes no width.")
                .child(frame(320., pages)),
        ];
        page(&INFO, sections, window, cx)
    }
}
