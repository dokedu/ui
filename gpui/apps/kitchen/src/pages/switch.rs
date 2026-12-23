use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "switch",
    title: "Switch",
    group: Group::Forms,
    description: "An on/off toggle for settings that apply right away.",
    build: |_, cx| cx.new(|_| SwitchPage::default()).into(),
};

pub struct SwitchPage {
    on: bool,
    show_archived: bool,
    hide_inactive: bool,
    public_profile: bool,
    single_sign_on: bool,
}

impl Default for SwitchPage {
    fn default() -> Self {
        Self { on: true, show_archived: true, hide_inactive: false, public_profile: true, single_sign_on: false }
    }
}

macro_rules! bind {
    ($cx:expr, $field:ident) => {
        $cx.listener(|this, on: &bool, _, cx| {
            this.$field = *on;
            cx.notify();
        })
    };
}

impl Render for SwitchPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example()
                .child(Switch::new("example").checked(self.on).label("Show archived teams").on_change(bind!(cx, on))),
            Section::new("States")
                .child(Switch::new("state-off").accessibility_label("Off"))
                .child(Switch::new("state-on").checked(true).accessibility_label("On"))
                .child(Switch::new("state-disabled").disabled(true).accessibility_label("Disabled"))
                .child(
                    Switch::new("state-disabled-on")
                        .checked(true)
                        .disabled(true)
                        .accessibility_label("Disabled and on"),
                ),
            Section::new("With a label").column().child(
                Stack::column()
                    .gap(Space::S2)
                    .align(Align::Start)
                    .child(
                        Switch::new("label-archived")
                            .label("Show archived workspaces")
                            .checked(self.show_archived)
                            .on_change(bind!(cx, show_archived)),
                    )
                    .child(
                        Switch::new("label-inactive")
                            .label("Hide inactive members")
                            .checked(self.hide_inactive)
                            .on_change(bind!(cx, hide_inactive)),
                    )
                    .child(Switch::new("label-disabled").label("Disabled").disabled(true)),
            ),
            Section::new("In a field").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(288.))
                    .child(
                        Field::new()
                            .label("Public profile")
                            .description("Anyone in the organization can see it")
                            .control(
                                Switch::new("field-public")
                                    .checked(self.public_profile)
                                    .on_change(bind!(cx, public_profile)),
                            ),
                    )
                    .child(Field::new().label("Single sign-on").error("Connect an identity provider first").control(
                        Switch::new("field-sso").checked(self.single_sign_on).on_change(bind!(cx, single_sign_on)),
                    )),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
