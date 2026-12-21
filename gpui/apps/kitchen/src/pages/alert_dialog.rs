use dokedu_ui::prelude::*;
use gpui_kit::{App, AppContext as _, ClickEvent, Context, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "alert-dialog",
    title: "Alert dialog",
    group: Group::Overlays,
    description: "Confirms a consequential action. Only its buttons or Escape close it; the cancel button gets the focus.",
    build: |_, cx| cx.new(|_| AlertDialogPage::new()).into(),
};

/// Which alert is showing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Alert {
    Delete,
    Leave,
    Transfer,
}

pub struct AlertDialogPage {
    open: Option<Alert>,
}

impl AlertDialogPage {
    fn new() -> Self {
        // `KITCHEN_OPEN=alert-dialog` (or `alert-dialog-body`) starts with an alert showing, for screenshots
        let open = match std::env::var("KITCHEN_OPEN").as_deref() {
            Ok("alert-dialog") => Some(Alert::Delete),
            Ok("alert-dialog-body") => Some(Alert::Transfer),
            _ => None,
        };
        Self { open }
    }
}

/// A list item with a disc in a 20px gutter, like a `list-disc pl-5` list.
fn bullet(text: &'static str) -> Stack {
    Stack::row()
        .child(
            Stack::row()
                .w(px(20.))
                .flex_shrink_0()
                .justify(Justify::End)
                .pr(Space::S1_5)
                .child(Text::new("•").color(Fg::Subtle)),
        )
        .child(Text::new(text).color(Fg::Subtle))
}

impl Render for AlertDialogPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity().downgrade();
        let set = move |open: Option<Alert>| {
            let me = me.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                _ = me.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                });
            }
        };
        let show = |which: Alert, _: &mut Context<Self>| set(Some(which));
        let open = self.open;
        let alert = |id: &'static str, which: Alert, cx: &mut Context<Self>| {
            AlertDialog::new(id, cx).open(open == Some(which)).on_open_change(cx.listener(
                |this, open: &bool, _, cx| {
                    if !*open {
                        this.open = None;
                        cx.notify();
                    }
                },
            ))
        };
        let sections = vec![
            Section::new("Destructive")
                .child(
                    Button::new("delete-workspace", "Delete workspace")
                        .tone(Tone::Danger)
                        .on_click(show(Alert::Delete, cx)),
                )
                .child(
                    alert("delete-alert", Alert::Delete, cx)
                        .title("Delete workspace?")
                        .description("All teams, files and members are removed for good. This can't be undone.")
                        .action("Delete")
                        .tone(Tone::Danger),
                ),
            Section::new("Neutral, without description")
                .child(Button::new("leave-team", "Leave team").on_click(show(Alert::Leave, cx)))
                .child(
                    alert("leave-alert", Alert::Leave, cx)
                        .title("Leave the design team?")
                        .cancel("Stay")
                        .action("Leave"),
                ),
            Section::new("With body")
                .child(Button::new("transfer", "Transfer ownership").on_click(show(Alert::Transfer, cx)))
                .child(
                    alert("transfer-alert", Alert::Transfer, cx)
                        .size(DialogSize::Md)
                        .title("Transfer ownership?")
                        .description("You'll become a regular member.")
                        .child(bullet("The new owner manages billing."))
                        .child(bullet("Only they can delete the organization."))
                        .action("Transfer"),
                ),
        ];
        page(&INFO, sections, window, cx)
    }
}
