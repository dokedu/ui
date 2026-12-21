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
    small_on: bool,
    show_archived: bool,
    small_label: bool,
    public_profile: bool,
    single_sign_on: bool,
}

impl Default for SwitchPage {
    fn default() -> Self {
        Self {
            on: true,
            small_on: true,
            show_archived: true,
            small_label: false,
            public_profile: true,
            single_sign_on: false,
        }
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
            Section::new("Sizes")
                .child(
                    Switch::new("size-md")
                        .checked(self.on)
                        .accessibility_label("Medium (default)")
                        .on_change(bind!(cx, on)),
                )
                .child(
                    Switch::new("size-sm")
                        .size(Size::Sm)
                        .checked(self.small_on)
                        .accessibility_label("Small")
                        .on_change(bind!(cx, small_on)),
                ),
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
                        Switch::new("label-small")
                            .size(Size::Sm)
                            .label("Small with a label")
                            .checked(self.small_label)
                            .on_change(bind!(cx, small_label)),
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
