use crate::scaffold::{Group, PageInfo, Section, page, page_scroll};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

pub const INFO: PageInfo = PageInfo {
    slug: "command",
    title: "Command",
    group: Group::Overlays,
    description: "A command palette: search a list of actions and links, then pick one with the keyboard or a click.",
    build: |_, cx| cx.new(|_| CommandPage).into(),
};
struct CommandPage;

fn action(id: &'static str, label: &'static str, icon: Icon, message: &'static str) -> CommandItem {
    CommandItem::new(id, label).leading(icon).on_select(move |_, cx| {
        toast(Toast::new(message), cx);
    })
}
impl Render for CommandPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Command::new("palette", Button::new("open-palette", "Open palette"))
            .default_open(std::env::var("KITCHEN_OPEN").as_deref() == Ok("command"))
            .placeholder("Type a command…")
            .group(
                "Workspace",
                [
                    action("new", "New workspace", Icon::Plus, "Workspace created").keywords(["add", "create"]),
                    action("rename", "Rename workspace", Icon::Pencil, "Renaming workspace").keywords(["edit"]),
                    action("copy", "Copy workspace link", Icon::Link, "Link copied"),
                ],
            )
            .group(
                "Team",
                [
                    action("invite", "Invite people", Icon::UserPlus, "Invite sent")
                        .keywords(["add", "member"])
                        .trailing(Kbd::new(["mod", "i"]).size(Size::Sm)),
                    action("team", "Show team", Icon::Users, "Opening team").keywords(["members"]),
                ],
            )
            .separator()
            .group(
                "Settings",
                [
                    action("settings", "Organization settings", Icon::Settings, "Opening settings")
                        .keywords(["preferences"]),
                    action("billing", "Billing", Icon::CreditCard, "Opening billing").keywords(["billing", "plan"]),
                    CommandItem::new("security", "Security").leading(Icon::Lock).disabled(true),
                    action("delete", "Delete workspace", Icon::Trash, "Workspace deleted")
                        .tone(Tone::Danger)
                        .keywords(["remove"]),
                ],
            );
        let actions = Command::new(
            "actions",
            Button::new("open-actions", "Actions").trailing(Kbd::new(["shift", "mod", "p"]).size(Size::Sm)),
        )
        .shortcut("shift+mod+p")
        .group(
            "Notifications",
            [
                action("mute", "Mute notifications", Icon::Bell, "Notifications muted"),
                action("remind", "Remind me later", Icon::Clock, "Reminder set"),
            ],
        );
        let scroll = page_scroll(INFO.slug, window, cx);
        let links = Command::new("links", Button::new("open-links", "Go to…")).placeholder("Jump to a section…").group(
            "Sections",
            [(1, "Default"), (2, "With shortcut"), (4, "Empty")].map(|(index, name)| {
                let scroll = scroll.clone();
                CommandItem::new(name, name).leading(Icon::ArrowRight).on_select(move |window, _| {
                    scroll.scroll_to_top_of_item(index);
                    window.refresh();
                })
            }),
        );
        let empty = Command::new("files", Button::new("open-files", "Search files"))
            .placeholder("Search files…")
            .empty("No files in this workspace yet.");
        let sections = vec![
            Section::example().child(palette),
            Section::new("With shortcut").child(actions),
            Section::new("Links").child(links),
            Section::new("Empty").child(empty),
        ];
        Stack::column().size_full().child(page(&INFO, sections, window, cx)).child(ToastViewport::new())
    }
}
