use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, Focusable as _, IntoElement, ParentElement as _, Render, Window, px};

use super::fields::{field, focus_on_open};
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "secret-input",
    title: "Secret input",
    group: Group::Forms,
    description: "For API keys, tokens and passwords: hidden until shown, and kept out of the clipboard while hidden.",
    build: |window, cx| cx.new(|cx| SecretInputPage::new(window, cx)).into(),
};

const KEY: &str = "example-api-key-1234";

pub struct SecretInputPage {
    key: Entity<InputState>,
    token: Entity<InputState>,
    medium: Entity<InputState>,
    small: Entity<InputState>,
    disabled: Entity<InputState>,
}

impl SecretInputPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let key =
            |window: &mut Window, cx: &mut Context<Self>| cx.new(|cx| InputState::new(window, cx).default_value(KEY));
        let page = Self {
            key: key(window, cx),
            token: cx.new(|cx| InputState::new(window, cx).placeholder("Paste a token")),
            medium: key(window, cx),
            small: key(window, cx),
            disabled: key(window, cx),
        };
        focus_on_open(&page.key.focus_handle(cx), window, cx);
        page
    }
}

impl Render for SecretInputPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("In a field").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(320.))
                    .child(field(
                        "API key",
                        Some("Stored encrypted; only admins can see it."),
                        None,
                        SecretInput::new(&self.key),
                    ))
                    .child(field(
                        "Token",
                        None,
                        Some("Paste a token to continue"),
                        SecretInput::new(&self.token).invalid(true),
                    )),
            ),
            Section::new("Sizes").column().child(
                Stack::column()
                    .gap(Space::S3)
                    .w(px(320.))
                    .child(SecretInput::new(&self.medium))
                    .child(SecretInput::new(&self.small).size(Size::Sm)),
            ),
            Section::new("Disabled").column().child(SecretInput::new(&self.disabled).disabled(true).w(px(320.))),
        ];
        page(&INFO, sections, window, cx)
    }
}
