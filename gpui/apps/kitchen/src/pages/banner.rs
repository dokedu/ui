use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "banner",
    title: "Banner",
    group: Group::Feedback,
    description: "An inline message about the page or section it sits in.",
    build: |_, cx| cx.new(|_| BannerPage { open: true, trial_open: true }).into(),
};

pub struct BannerPage {
    open: bool,
    trial_open: bool,
}

impl Render for BannerPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let icon = |tone: Tone| match tone {
            Tone::Danger => Icon::Close,
            Tone::Success => Icon::Check,
            Tone::Warning => Icon::Warning,
            _ => Icon::Info,
        };
        let mut dismiss = Section::new("Actions and dismiss");
        if self.open {
            dismiss = dismiss.child(
                Banner::new("payment")
                    .tone(Tone::Danger)
                    .leading(Icon::Close)
                    .title("Payment failed")
                    .description("We couldn't charge the card on file for this organization.")
                    .action_button(Button::new("banner-update-card", "Update card"))
                    .on_dismiss(cx.listener(|this, _: &(), _, cx| {
                        this.open = false;
                        cx.notify();
                    })),
            );
        }
        if self.trial_open {
            dismiss = dismiss.child(
                Banner::new("trial")
                    .tone(Tone::Warning)
                    .leading(Icon::Warning)
                    .title("Your trial ends in three days.")
                    .action_button(Button::new("banner-choose-plan", "Choose a plan"))
                    .on_dismiss(cx.listener(|this, _: &(), _, cx| {
                        this.trial_open = false;
                        cx.notify();
                    })),
            );
        }
        if !self.open || !self.trial_open {
            dismiss =
                dismiss.child(Button::new("banner-show", "Show again").on_click(cx.listener(|this, _, _, cx| {
                    this.open = true;
                    this.trial_open = true;
                    cx.notify();
                })));
        }
        let sections = vec![
            Section::example().child(
                Banner::new("workspace")
                    .leading(Icon::Info)
                    .title("Workspace updated")
                    .description("The workspace settings were updated for every member."),
            ),
            Section::new("Tones").children(Tone::ALL.map(|tone| {
                Banner::new(SharedString::from(format!("tone-{}", tone.name())))
                    .tone(tone)
                    .leading(icon(tone))
                    .title(format!("{tone:?}"))
                    .description("The workspace settings were updated for every member.")
            })),
            Section::new("Title or description only")
                .child(Banner::new("title-only").tone(Tone::Info).title("Invitations expire after seven days."))
                .child(
                    Banner::new("description-only")
                        .tone(Tone::Warning)
                        .description("Your trial ends in three days. Choose a plan to keep your workspace."),
                ),
            dismiss,
            Section::new("With and without an icon")
                .child(Banner::new("with-icon").leading(Icon::Users).title("Three people joined your team this week."))
                .child(
                    Banner::new("without-icon")
                        .tone(Tone::Purple)
                        .title("Without an icon")
                        .description("Leave #leading out."),
                ),
        ];
        page(&INFO, sections, window, cx)
    }
}
