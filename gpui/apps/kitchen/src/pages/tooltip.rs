use std::time::Duration;

use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "tooltip",
    title: "Tooltip",
    group: Group::Overlays,
    description: "A short label on hover or keyboard focus.",
    build: |_, cx| cx.new(|_| TooltipPage { disabled: true }).into(),
};

pub struct TooltipPage {
    disabled: bool,
}

impl Render for TooltipPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `KITCHEN_OPEN=tooltip` shows a few tooltips at once, `tooltip-long` the long one, for screenshots
        let open = std::env::var("KITCHEN_OPEN").unwrap_or_default();
        let force = |tooltip: Tooltip, when: &str| if open == when { tooltip.open(true) } else { tooltip };
        // `KITCHEN_OPEN=tooltip-group` shows the shared tooltip on "Team"
        let force_group =
            |group: TooltipGroup, open: &str| if open == "tooltip-group" { group.open_on(1) } else { group };
        let sections = vec![
            Section::example().child(force(
                Tooltip::new("workspace-tip", "Invite people to the workspace")
                    .trigger(Button::new("workspace-invite", "Invite")),
                "tooltip-invite",
            )),
            Section::new("Icon buttons")
                .child(force(
                    Tooltip::new("settings-tip", "Settings")
                        .trigger(Button::icon("settings", Icon::Settings, "Settings").variant(Variant::Ghost)),
                    "tooltip",
                ))
                .child(
                    Tooltip::new("invite-tip", "Invite people")
                        .trigger(Button::icon("invite", Icon::Users, "Invite people").variant(Variant::Ghost)),
                )
                .child(
                    Tooltip::new("delete-tip", "Delete").trigger(
                        Button::icon("delete", Icon::Trash, "Delete").variant(Variant::Ghost).tone(Tone::Danger),
                    ),
                ),
            Section::new("Group").child(
                TooltipGroup::new("formatting")
                    .toolbar()
                    .item(Button::icon("bold", Icon::Bold, "Bold").variant(Variant::Ghost), "Bold")
                    .item(Button::icon("italic", Icon::Italic, "Italic").variant(Variant::Ghost), "Italic")
                    .item(Button::icon("underline", Icon::Underline, "Underline").variant(Variant::Ghost), "Underline")
                    .item(
                        Button::icon("strike", Icon::Strikethrough, "Strikethrough").variant(Variant::Ghost),
                        "Strikethrough",
                    ),
            ),
            Section::new("Sides").children(Side::ALL.map(|side| {
                Tooltip::new(SharedString::from(format!("side-{}-tip", side.name())), format!("On the {}", side.name()))
                    .side(side)
                    .trigger(Button::new(SharedString::from(format!("side-{}", side.name())), side.name()))
            })),
            Section::new("Content slot")
                .child(force(
                    Tooltip::new("shortcut-tip", "Search").shortcut("⌘K").trigger(Button::new("shortcut", "Shortcut")),
                    "tooltip",
                ))
                .child(force(
                    Tooltip::new(
                        "long-tip",
                        "Long labels wrap at a readable width instead of running across the screen, like this one does.",
                    )
                    .trigger(Button::new("long", "Long label")),
                    "tooltip-long",
                )),
            Section::new("One tooltip for many targets")
                .child(force_group(
                    // Like Dokedu's example, it follows the pointer right away
                    TooltipGroup::new("members-tip")
                        .delay(Duration::ZERO)
                        .item(Button::new("member-workspace", "Workspace"), "Workspace")
                        .item(Button::new("member-team", "Team"), "Team")
                        .item(Button::new("member-organization", "Organization"), "Organization"),
                    &open,
                )),
            Section::new("Disabled").child(
                Tooltip::new("disabled-tip", "You won't see this while disabled").disabled(self.disabled).trigger(
                    Button::new("disabled", if self.disabled { "Tooltip off" } else { "Tooltip on" }).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.disabled = !this.disabled;
                            cx.notify();
                        }),
                    ),
                ),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
