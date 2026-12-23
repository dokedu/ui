use dokedu_ui::prelude::*;
use gpui_kit::{App, AppContext as _, ClickEvent, Context, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "link",
    title: "Link",
    group: Group::Actions,
    description: "A text link in the accent color.",
    build: |_, cx| cx.new(|_| LinkPage).into(),
};

pub struct LinkPage;

pub(super) fn navigate(slug: &'static str) -> impl Fn(&ClickEvent, &mut Window, &mut App) {
    move |_, _, cx| {
        if let Some(kitchen) = cx.try_global::<crate::scaffold::Navigator>().map(|n| n.0.clone()) {
            _ = kitchen.update(cx, |kitchen, cx| kitchen.go_to(slug, cx));
        }
    }
}
impl Render for LinkPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(
                Stack::row()
                    .wrap()
                    .align(Align::Baseline)
                    .child(Text::new("Invite people from the\u{a0}").color(Fg::Subtle))
                    .child(Link::new("link-members", "members page").on_click(navigate("button")))
                    .child(Text::new(", or read\u{a0}").color(Fg::Subtle))
                    .child(Link::new("link-roles", "how roles work").trailing(Icon::Link).href("https://example.com"))
                    .child(Text::new("\u{a0}first.").color(Fg::Subtle)),
            ),
            Section::new("Sizes")
                .child(Link::new("link-xs", "Extra small").on_click(navigate("overview")).size(TextSize::Xs))
                .child(Link::new("link-sm", "Small").on_click(navigate("overview")))
                .child(Link::new("link-base", "Base").on_click(navigate("overview")).size(TextSize::Base)),
            Section::new("Icons").child(
                Link::new("link-back", "Back to workspace").on_click(navigate("overview")).leading(Icon::ArrowLeft),
            ),
            Section::new("Plain")
                .child(
                    Link::new("repo", "team/website")
                        .plain(Fg::Default)
                        .leading(Icon::Folder)
                        .href("https://example.com/team/website"),
                )
                .child(
                    Link::new("commit", "4f2a91c")
                        .plain(Fg::Subtle)
                        .mono()
                        .href("https://example.com/team/website/commit/4f2a91c"),
                ),
            Section::new("New tab")
                .child(Link::new("external", "Opens in a new tab").href("https://example.com"))
                .child(Link::new("here", "Opens here").href("https://example.com"))
                .child(Link::new("internal", "Internal, in a new tab").on_click(|_, _, _| {
                    // Each kitchen owns one global Navigator. Give the new window independent navigation.
                    if let Ok(exe) = std::env::current_exe()
                        && let Ok(mut child) = std::process::Command::new(exe).env("KITCHEN_PAGE", "overview").spawn()
                    {
                        std::thread::spawn(move || {
                            let _ = child.wait();
                        });
                    }
                })),
            Section::new("Truncate").child(
                Link::new("long", "organization/a-repository-with-a-long-name")
                    .plain(Fg::Default)
                    .leading(Icon::Folder)
                    .truncate()
                    .w(px(160.))
                    .href("https://example.com"),
            ),
            Section::new("Without a link")
                .child(Link::new("unlinked", "team/website").plain(Fg::Default).leading(Icon::Folder).unlinked()),
        ];
        page(&INFO, sections, window, cx)
    }
}
