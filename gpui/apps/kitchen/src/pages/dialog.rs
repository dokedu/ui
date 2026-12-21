use dokedu_ui::prelude::*;
use gpui_kit::{
    App, AppContext as _, ClickEvent, Context, Entity, IntoElement, ParentElement as _, Render, SharedString, Window,
};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "dialog",
    title: "Dialog",
    group: Group::Overlays,
    description: "A modal window for a focused task. Closes on Escape, an outside click or its buttons.",
    build: |window, cx| cx.new(|cx| DialogPage::new(window, cx)).into(),
};

/// Which dialog is open.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    Form,
    Size(DialogSize),
    Terms,
    Notice,
    Members,
}

pub struct DialogPage {
    open: Option<Open>,
    /// The confirmation on top of the members dialog.
    removing: bool,
    name: Entity<InputState>,
}

impl DialogPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // `KITCHEN_OPEN=dialog` (or `dialog-lg`, `dialog-long`, `dialog-notice`, `dialog-nested`) starts with a
        // dialog showing, for screenshots
        let wanted = std::env::var("KITCHEN_OPEN").unwrap_or_default();
        let open = match wanted.as_str() {
            "dialog" => Some(Open::Form),
            "dialog-sm" => Some(Open::Size(DialogSize::Sm)),
            "dialog-lg" => Some(Open::Size(DialogSize::Lg)),
            "dialog-long" => Some(Open::Terms),
            "dialog-notice" => Some(Open::Notice),
            "dialog-members" | "dialog-nested" => Some(Open::Members),
            _ => None,
        };
        Self {
            open,
            removing: wanted == "dialog-nested",
            name: cx.new(|cx| InputState::new(window, cx).default_value("Design team")),
        }
    }
}

impl Render for DialogPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity().downgrade();
        let set = move |open: Option<Open>| {
            let me = me.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                _ = me.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                });
            }
        };
        let show = |which: Open, _: &mut Context<Self>| set(Some(which));
        let close = |_: &mut Context<Self>| set(None);
        let open = self.open;
        let dialog = |id: SharedString, which: Open, cx: &mut Context<Self>| {
            Dialog::new(id, cx).open(open == Some(which)).on_open_change(cx.listener(|this, open: &bool, _, cx| {
                if !*open {
                    this.open = None;
                    cx.notify();
                }
            }))
        };
        let sections = vec![
            Section::new("Form").child(Button::new("open-dialog", "Rename team").on_click(show(Open::Form, cx))).child(
                dialog("rename-dialog".into(), Open::Form, cx)
                    .title("Rename team")
                    .description("Everyone on the team sees the new name.")
                    .child(Field::new().label("Name").control(Input::new(&self.name)))
                    .footer(
                        Stack::row()
                            .gap(Space::S2)
                            .child(Button::new("dialog-cancel", "Cancel").on_click(close(cx)))
                            .child(Button::new("dialog-save", "Save").variant(Variant::Solid).on_click(close(cx))),
                    ),
            ),
            Section::new("Sizes")
                .children(DialogSize::ALL.map(|size| {
                    Button::new(SharedString::from(format!("size-{}", size.name())), format!("Size {}", size.name()))
                        .on_click(show(Open::Size(size), cx))
                }))
                .children(DialogSize::ALL.map(|size| {
                    dialog(SharedString::from(format!("size-{}-dialog", size.name())), Open::Size(size), cx)
                        .size(size)
                        .title(format!("Size {}", size.name()))
                        .child(
                            Text::new("The panel grows up to its size and shrinks on small screens.").color(Fg::Subtle),
                        )
                        .footer(
                            Button::new(SharedString::from(format!("size-{}-done", size.name())), "Done")
                                .variant(Variant::Solid)
                                .on_click(close(cx)),
                        )
                })),
            Section::new("Long content")
                .description("The body scrolls; the footer stays at the bottom.")
                .child(Button::new("terms", "Terms").on_click(show(Open::Terms, cx)))
                .child(
                    dialog("terms-dialog".into(), Open::Terms, cx)
                        .title("Workspace terms")
                        .description("Read them before you continue.")
                        .children((1..=20).map(|n| {
                            Text::new(format!(
                                "Section {n}. Members of the organization can create teams, invite people and share \
                                 files inside the workspace. Admins decide who can see what."
                            ))
                            .color(Fg::Subtle)
                        }))
                        .footer_leading(Button::new("terms-download", "Download").variant(Variant::Link))
                        .footer(
                            Stack::row()
                                .gap(Space::S2)
                                .child(Button::new("terms-decline", "Decline").on_click(close(cx)))
                                .child(
                                    Button::new("terms-accept", "Accept").variant(Variant::Solid).on_click(close(cx)),
                                ),
                        ),
                ),
            Section::new("Without close button or footer")
                .child(Button::new("notice", "Notice").on_click(show(Open::Notice, cx)))
                .child(
                    dialog("notice-dialog".into(), Open::Notice, cx)
                        .title("Maintenance tonight")
                        .closable(false)
                        .child(
                            Text::new("The workspace is read-only from 22:00 to 23:00. Press Escape to close.")
                                .color(Fg::Subtle),
                        ),
                ),
            Section::new("Nested")
                .description("A dialog opened from another steps the first one back.")
                .child(Button::new("members", "Members").on_click(show(Open::Members, cx)))
                .child(
                    dialog("members-dialog".into(), Open::Members, cx)
                        .title("Members")
                        .description("People in this workspace.")
                        .child(
                            Text::new("Remove someone to see a confirmation on top of this dialog.").color(Fg::Subtle),
                        )
                        .footer(Button::new("remove-ada", "Remove Ada").tone(Tone::Danger).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.removing = true;
                                cx.notify();
                            },
                        ))),
                )
                // After the members dialog, so it opens on top of it
                .child(
                    AlertDialog::new("remove-ada-alert", cx)
                        .open(self.removing)
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.removing = *open;
                            cx.notify();
                        }))
                        .title("Remove Ada?")
                        .description("She loses access right away.")
                        .action("Remove")
                        .tone(Tone::Danger),
                ),
        ];
        page(&INFO, sections, window, cx)
    }
}
