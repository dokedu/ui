use dokedu_ui::prelude::*;
use gpui_kit::{
    App, AppContext as _, ClickEvent, Context, Entity, Focusable as _, IntoElement, ParentElement as _, Render,
    SharedString, Window, px,
};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "popover",
    title: "Popover",
    group: Group::Overlays,
    description: "A floating panel next to its trigger for small forms and details.",
    build: |window, cx| cx.new(|cx| PopoverPage::new(window, cx)).into(),
};

pub struct PopoverPage {
    inviting: bool,
    email: Entity<InputState>,
}

impl PopoverPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            // `KITCHEN_OPEN=popover` starts with the form open, for screenshots
            inviting: std::env::var("KITCHEN_OPEN").as_deref() == Ok("popover"),
            email: cx.new(|cx| InputState::new(window, cx).placeholder("name@example.com")),
        }
    }
}

impl Render for PopoverPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity().downgrade();
        let close = |_: &mut Context<Self>| {
            let me = me.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                _ = me.update(cx, |this, cx| {
                    this.inviting = false;
                    cx.notify();
                });
            }
        };
        let sections = vec![
            Section::new("Form").child(
                Popover::new("invite", Button::new("invite-trigger", "Invite").leading(Icon::Users))
                    .open(self.inviting)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.inviting = *open;
                        cx.notify();
                    }))
                    .width(px(288.))
                    .initial_focus(self.email.focus_handle(cx))
                    .child(
                        Field::new()
                            .label("Email")
                            .description("They'll join the workspace as a member.")
                            .control(Input::new(&self.email)),
                    )
                    .child(
                        Stack::row()
                            .gap(Space::S2)
                            .justify(Justify::End)
                            .child(Button::new("invite-cancel", "Cancel").size(Size::Sm).on_click(close(cx)))
                            .child(
                                Button::new("invite-send", "Send invite")
                                    .size(Size::Sm)
                                    .variant(Variant::Solid)
                                    .on_click(close(cx)),
                            ),
                    ),
            ),
            Section::new("Sides").children(Side::ALL.map(|side| {
                Popover::new(SharedString::from(format!("side-{}", side.name())), {
                    Button::new(SharedString::from(format!("side-{}-trigger", side.name())), side.name())
                })
                .side(side)
                .align(SideAlign::Center)
                .child(Text::new(format!("Opens on the {}.", side.name())).color(Fg::Subtle))
            })),
            Section::new("Icon trigger").child(
                Popover::new(
                    "workspace-info",
                    Button::icon("workspace-info-trigger", Icon::Globe, "Workspace info").variant(Variant::Ghost),
                )
                .align(SideAlign::End)
                .width(px(256.))
                .child(
                    Stack::column()
                        .gap(Space::S1)
                        .child(Text::new("Public workspace").weight(Weight::Medium).color(Fg::Strong))
                        .child(Text::new("Anyone with the link can view it.").color(Fg::Subtle)),
                ),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
