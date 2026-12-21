use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, Focusable as _, IntoElement, ParentElement as _, Render, Window, px};

use super::fields::{field, focus_on_open};
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "textarea",
    title: "Textarea",
    group: Group::Forms,
    description: "A multi-line text field.",
    build: |window, cx| cx.new(|cx| TextareaPage::new(window, cx)).into(),
};

pub struct TextareaPage {
    example: Entity<TextareaState>,
    note: Entity<TextareaState>,
    small_note: Entity<TextareaState>,
    message: Entity<TextareaState>,
    about: Entity<TextareaState>,
    bio: Entity<TextareaState>,
    disabled: Entity<TextareaState>,
}

impl TextareaPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let rows = |placeholder: &'static str, value: &'static str, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| TextareaState::new(window, cx).rows(3).placeholder(placeholder).default_value(value))
        };
        let page = Self {
            example: rows("Describe the team", "", window, cx),
            note: rows("Medium (default)", "", window, cx),
            small_note: rows("Small", "", window, cx),
            message: cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, 7).placeholder("Write a message")),
            about: rows("", "", window, cx),
            bio: rows("", "Short", window, cx),
            disabled: rows("", "Can't change this", window, cx),
        };
        focus_on_open(&page.example.focus_handle(cx), window, cx);
        page
    }
}

impl Render for TextareaPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(Textarea::new(&self.example).w(px(288.))),
            Section::new("Sizes").column().child(
                Stack::column()
                    .gap(Space::S3)
                    .w(px(288.))
                    .child(Textarea::new(&self.note))
                    .child(Textarea::new(&self.small_note).size(Size::Sm)),
            ),
            Section::new("Autosize").column().child(Textarea::new(&self.message).resizable(false).w(px(288.))),
            Section::new("In a field").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(288.))
                    .child(field("About the team", Some("Shown on the team page"), None, Textarea::new(&self.about)))
                    .child(field(
                        "Bio",
                        None,
                        Some("Write at least 20 characters"),
                        Textarea::new(&self.bio).invalid(true),
                    ))
                    .child(field("Disabled", None, None, Textarea::new(&self.disabled).disabled(true))),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
