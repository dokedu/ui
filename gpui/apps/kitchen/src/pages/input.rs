use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, Focusable as _, IntoElement, ParentElement as _, Render, Window, px};

use super::fields::focus_on_open;
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "input",
    title: "Input",
    group: Group::Forms,
    description: "A one-line text field.",
    build: |window, cx| cx.new(|cx| InputPage::new(window, cx)).into(),
};

pub struct InputPage {
    example: Entity<InputState>,
    key: Entity<InputState>,
    token: Entity<InputState>,
    disabled_key: Entity<InputState>,
    name: Entity<InputState>,
    small_name: Entity<InputState>,
    email: Entity<InputState>,
    field_name: Entity<InputState>,
    field_email: Entity<InputState>,
    field_disabled: Entity<InputState>,
}

impl InputPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let key = |window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| InputState::new(window, cx).default_value("example-api-key-1234"))
        };
        let page = Self {
            key: key(window, cx),
            disabled_key: key(window, cx),
            token: cx.new(|cx| InputState::new(window, cx).placeholder("Paste a token")),
            example: cx.new(|cx| InputState::new(window, cx).placeholder("Workspace name")),
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Medium (default)")),
            small_name: cx.new(|cx| InputState::new(window, cx).placeholder("Small")),
            email: cx.new(|cx| InputState::new(window, cx).placeholder("Email")),
            field_name: cx.new(|cx| InputState::new(window, cx)),
            field_email: cx.new(|cx| InputState::new(window, cx).default_value("not-an-email")),
            field_disabled: cx.new(|cx| InputState::new(window, cx).default_value("Can't change this")),
        };
        focus_on_open(&page.example.focus_handle(cx), window, cx);
        page
    }
}

impl Render for InputPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(Input::new(&self.example).w(px(288.))),
            Section::new("Sizes").column().child(
                Stack::column()
                    .gap(Space::S3)
                    .w(px(288.))
                    .child(Input::new(&self.name))
                    .child(Input::new(&self.small_name).size(Size::Sm)),
            ),
            Section::new("With icons").child(Input::new(&self.email).leading(Icon::Mail).w(px(288.))),
            Section::new("In a field").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(288.))
                    .child(
                        Field::new()
                            .label("Name")
                            .description("Shown to everyone in the workspace")
                            .control(Input::new(&self.field_name)),
                    )
                    .child(
                        Field::new()
                            .label("Email")
                            .error("Enter a valid email address")
                            .control(Input::new(&self.field_email)),
                    )
                    .child(Field::new().label("Disabled").control(Input::new(&self.field_disabled).disabled(true))),
            ),
            Section::new("Secret").child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(288.))
                    .child(
                        Field::new()
                            .label("API key")
                            .description("Stored encrypted. Only admins can see it.")
                            .control(SecretInput::new(&self.key)),
                    )
                    .child(
                        Field::new()
                            .label("Token")
                            .error("Paste a token to continue")
                            .control(SecretInput::new(&self.token)),
                    )
                    .child(Field::new().label("Disabled").control(SecretInput::new(&self.disabled_key).disabled(true))),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
