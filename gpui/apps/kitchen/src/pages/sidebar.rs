use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use super::app_shell::Demo;
use gpui_kit::{Entity, SharedString};

pub const INFO: PageInfo = PageInfo {
    slug: "sidebar",
    title: "Sidebar",
    group: Group::Layout,
    description: "The app's main navigation.",
    build: |w, cx| {
        cx.new(|cx| SidebarPage {
            demo: cx.new(|cx| Demo::new(0, false, w, cx)),
            workspace: "Acme".into(),
            active: false,
        })
        .into()
    },
};

pub(super) fn workspace(id: &'static str, value: &SharedString, create: bool) -> Combobox {
    let selector = Sidebar::workspace(id, value.clone(), value.clone())
        .options(["Acme", "Northwind", "Globex"].map(|v| SelectOption::new(v, v)));
    if create {
        selector.action(ComboboxAction::new("New workspace").leading(Icon::Plus).on_select(|_, cx| {
            toast(Toast::new("New workspace"), cx);
        }))
    } else {
        selector
    }
}
struct SidebarPage {
    demo: Entity<Demo>,
    workspace: SharedString,
    active: bool,
}
impl Render for SidebarPage {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let switcher = |id, create| {
            workspace(id, &self.workspace, create).on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
                if let Some(value) = values.first() {
                    this.workspace = value.clone();
                    cx.notify()
                }
            }))
        };
        let links = Sidebar::new("links")
            .standalone_group()
            .w(px(240.))
            .group(
                SidebarGroup::new("links-list")
                    .link(SidebarLink::new("current", "Current page").leading(Icon::Star).active(true))
                    .link(SidebarLink::new("count", "With a count").leading(Icon::Inbox).count(12))
                    .link(SidebarLink::new("indicator", "With a dot").leading(Icon::Bell).indicator())
                    .link(
                        SidebarLink::new("badge", "With a badge")
                            .leading(Icon::Folder)
                            .decoration(Badge::new("New").tone(Tone::Info)),
                    )
                    .link(SidebarLink::new("no-icon", "Without an icon"))
                    .link(SidebarLink::new("in-place", "Without a route").leading(Icon::Sidebar).active(self.active))
                    .link(SidebarLink::new("forced", "Forced active").leading(Icon::Settings).active(true)),
            )
            .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                if key.as_ref() == "in-place" {
                    this.active = !this.active;
                    cx.notify()
                }
            }));
        let groups = Sidebar::new("groups")
            .bordered()
            .group(
                SidebarGroup::new("sidebar-teams")
                    .label("Teams")
                    .collapsible()
                    .link(SidebarLink::new("team-design", "Design").leading(Icon::Users))
                    .link(SidebarLink::new("team-engineering", "Engineering").leading(Icon::Users).count(3)),
            )
            .group(
                SidebarGroup::new("sidebar-projects")
                    .label("Projects")
                    .link(SidebarLink::new("website", "Website").leading(Icon::Folder))
                    .link(SidebarLink::new("mobile", "Mobile app").leading(Icon::Folder)),
            );
        let pages = Sidebar::new("sidebar-pages")
            .bordered()
            .header(switcher("pages-workspace", false))
            .group(SidebarGroup::new("pages").label("Pages").links(
                crate::pages::ordered().into_iter().map(|p| SidebarLink::new(format!("overflow-{}", p.slug), p.title)),
            ))
            .footer_link(SidebarLink::new("pages-settings", "Settings").leading(Icon::Settings));
        let sections = vec![
            Section::example().frame(640.).child(self.demo.clone()),
            Section::new("Workspace switcher").child(Stack::row().w(px(256.)).child(switcher("workspace", true))),
            Section::new("Links").child(links),
            Section::new("Groups").frame(384.).child(groups),
            Section::new("Overflowing content").frame(384.).child(pages),
        ];
        Stack::column().size_full().child(page(&INFO, sections, w, cx)).child(ToastViewport::new())
    }
}
