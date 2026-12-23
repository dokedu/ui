use dokedu_ui::prelude::*;
use gpui_kit::{App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use super::fields::field;
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "tags-input",
    title: "Tags input",
    group: Group::Forms,
    description: "Free-form values as removable chips.",
    build: |_, cx| cx.new(|_| TagsInputPage::new()).into(),
};

pub struct TagsInputPage {
    example: Vec<SharedString>,
    keywords: Vec<SharedString>,
    small_keywords: Vec<SharedString>,
    limited: Vec<SharedString>,
    domains: Vec<SharedString>,
    empty: Vec<SharedString>,
}

impl TagsInputPage {
    fn new() -> Self {
        let pair = || vec![SharedString::from("design"), "planning".into()];
        Self {
            example: pair(),
            keywords: pair(),
            small_keywords: pair(),
            limited: pair(),
            domains: vec!["example.com".into()],
            empty: Vec::new(),
        }
    }
}

/// Writes a tags input's new list back into one of the page's fields.
fn update(
    cx: &mut Context<TagsInputPage>,
    slot: fn(&mut TagsInputPage) -> &mut Vec<SharedString>,
) -> impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static {
    let this = cx.entity().downgrade();
    move |tags, _, cx| {
        _ = this.update(cx, |this, cx| {
            *slot(this) = tags.clone();
            cx.notify();
        });
    }
}

impl Render for TagsInputPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(
                TagsInput::new("example")
                    .tags(self.example.clone())
                    .placeholder("Add a keyword")
                    .on_change(update(cx, |p| &mut p.example))
                    .w(px(320.)),
            ),
            Section::new("Sizes").column().child(
                Stack::column()
                    .gap(Space::S3)
                    .w(px(320.))
                    .child(
                        TagsInput::new("keywords")
                            .tags(self.keywords.clone())
                            .placeholder("Add a keyword")
                            .on_change(update(cx, |p| &mut p.keywords)),
                    )
                    .child(
                        TagsInput::new("small-keywords")
                            .tags(self.small_keywords.clone())
                            .placeholder("Add a keyword")
                            .size(Size::Sm)
                            .on_change(update(cx, |p| &mut p.small_keywords)),
                    ),
            ),
            Section::new("Limit").column().child(
                TagsInput::new("limited")
                    .tags(self.limited.clone())
                    .max(3)
                    .placeholder("Add a keyword")
                    .on_change(update(cx, |p| &mut p.limited))
                    .w(px(320.)),
            ),
            Section::new("In a field").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(320.))
                    .child(field(
                        "Allowed domains",
                        Some("People with these email domains can join the workspace"),
                        None,
                        TagsInput::new("domains")
                            .tags(self.domains.clone())
                            .placeholder("Add a domain")
                            .on_change(update(cx, |p| &mut p.domains)),
                    ))
                    .child(field(
                        "Allowed domains",
                        None,
                        Some("Add at least one domain"),
                        TagsInput::new("empty-domains")
                            .tags(self.empty.clone())
                            .placeholder("Add a domain")
                            .invalid(true)
                            .on_change(update(cx, |p| &mut p.empty)),
                    ))
                    .child(field(
                        "Disabled",
                        None,
                        None,
                        TagsInput::new("disabled-domains").tags(["example.com"]).disabled(true),
                    )),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
