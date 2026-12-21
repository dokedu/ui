use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "toast",
    title: "Toast",
    group: Group::Feedback,
    description: "Short notifications from toast(). Apps render a ToastViewport once in their root view; this page renders its own.",
    build: |_, cx| cx.new(ToastPage::new).into(),
};

pub struct ToastPage {
    mode: ToastMode,
}

impl ToastPage {
    fn new(cx: &mut Context<Self>) -> Self {
        // `KITCHEN_OPEN=toast` starts with a few toasts showing, for screenshots
        if std::env::var("KITCHEN_OPEN").as_deref() == Ok("toast") {
            toast(Toast::new("Event created").duration(None), cx);
            toast(Toast::danger("Couldn’t save changes").duration(None), cx);
            toast(Toast::success("Invite sent").description("We emailed everyone on the team.").duration(None), cx);
        }
        Self { mode: ToastMode::Stack }
    }
}

impl Render for ToastPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let modes = [ToastMode::Stack, ToastMode::Dedup];
        let show = |id: &'static str, label: &'static str, make: fn() -> Toast| {
            Button::new(id, label).on_click(move |_, _, cx| {
                toast(make(), cx);
            })
        };
        let sections = vec![
            Section::new("Modes")
                .description(
                    "Stack piles toasts up and fans them out on hover or focus. Dedup lists them and pulses an open \
                     toast with the same title and tone instead of adding another. Switching clears the toasts.",
                )
                .column()
                .child(
                    Stack::column()
                        .w_full()
                        .gap(Space::S6)
                        .align(Align::Center)
                        .child(
                            Segmented::new("toast-mode")
                                .item(SegmentedItem::label("Stack"))
                                .item(SegmentedItem::label("Dedup"))
                                .selected(modes.iter().position(|m| *m == self.mode).unwrap_or(0))
                                .on_change(cx.listener(move |this, ix: &usize, _, cx| {
                                    this.mode = modes[*ix];
                                    cx.notify();
                                })),
                        )
                        .child(
                            Stack::row()
                                .wrap()
                                .gap(Space::S3)
                                .justify(Justify::Center)
                                .child(show("toast-default", "Default", || Toast::new("Event created")))
                                .child(show("toast-success", "Success", || Toast::success("Changes saved")))
                                .child(show("toast-danger", "Danger", || Toast::danger("Couldn’t save changes")))
                                .child(show("toast-info", "Info", || Toast::info("New version available")))
                                .child(show("toast-warning", "Warning", || Toast::warning("Storage almost full")))
                                .child(show("toast-description", "With description", || {
                                    Toast::success("Invite sent").description("We emailed everyone on the team.")
                                }))
                                .child(show("toast-action", "With action", || {
                                    Toast::new("File moved to trash").action("Undo", |_, _| {})
                                }))
                                .child(show("toast-sticky", "Stays open", || {
                                    Toast::new("Uploading files").description("Stays until closed.").duration(None)
                                }))
                                .child(
                                    Button::new("toast-close-all", "Close all")
                                        .variant(Variant::Ghost)
                                        .on_click(|_, _, cx| dismiss_all_toasts(cx)),
                                ),
                        ),
                ),
        ];
        Stack::column().size_full().child(page(&INFO, sections, window, cx)).child(ToastViewport::new().mode(self.mode))
    }
}
