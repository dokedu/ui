use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "button",
    title: "Button",
    group: Group::Actions,
    description: "Actions and links.",
    build: |_, cx| cx.new(|_| ButtonPage).into(),
};

pub struct ButtonPage;

const SIZES: [(Size, &str); 3] = [(Size::Md, "Medium"), (Size::Sm, "Small"), (Size::Inline, "Inline")];

fn id(parts: impl std::fmt::Display) -> SharedString {
    SharedString::from(parts.to_string())
}

impl Render for ButtonPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sections: Vec<Section> = Tone::ALL
            .map(|tone| {
                Section::new(match tone {
                    Tone::Neutral => "Neutral",
                    Tone::Danger => "Danger",
                    Tone::Success => "Success",
                    Tone::Warning => "Warning",
                    Tone::Info => "Info",
                    Tone::Purple => "Purple",
                })
                .children(Variant::ALL.map(|variant| {
                    Button::new(id(format_args!("{}-{}", tone.name(), variant.name())), variant.name())
                        .variant(variant)
                        .tone(tone)
                }))
            })
            .into_iter()
            .collect();

        sections.insert(0, Section::example().child(Button::new("invite", "Invite people")));
        sections.push(Section::new("Sizes").children(
            SIZES.map(|(size, label)| Button::new(id(format_args!("size-{}", size.name())), label).size(size)),
        ));
        sections.push(
            Section::new("Icons")
                .child(Button::new("icons-new", "New").variant(Variant::Solid).leading(Icon::Plus))
                .child(Button::new("icons-options", "Options").trailing(ChevronDirection::Down))
                .children(SIZES.map(|(size, _)| {
                    Button::icon(id(format_args!("icons-gear-{}", size.name())), Icon::Settings, "Settings")
                        .variant(Variant::Ghost)
                        .size(size)
                })),
        );
        sections.push(Section::new("Leading and trailing").column().children(SIZES.map(|(size, _)| {
            Stack::row()
                .gap(Space::S2)
                .child(Button::new(id(format_args!("lt-new-{}", size.name())), "New").size(size).leading(Icon::Plus))
                .child(
                    Button::new(id(format_args!("lt-options-{}", size.name())), "Options")
                        .size(size)
                        .trailing(ChevronDirection::Down),
                )
                .child(
                    Button::new(id(format_args!("lt-ada-{}", size.name())), "Ada Lovelace")
                        .size(size)
                        .variant(Variant::Ghost)
                        .leading(Avatar::new("Ada Lovelace")),
                )
                .child(
                    Button::new(id(format_args!("lt-acme-{}", size.name())), "Acme")
                        .size(size)
                        .variant(Variant::Ghost)
                        .leading(Avatar::new("Acme").square())
                        .trailing(ChevronDirection::UpDown),
                )
        })));
        sections.push(Section::new("Narrow").column().children(SIZES.map(|(size, label)| {
            Stack::row()
                .gap(Space::S2)
                .child(
                    Button::icon(id(format_args!("narrow-i-{}", size.name())), ChevronDirection::UpDown, "More")
                        .size(size),
                )
                .child(
                    Button::icon(id(format_args!("narrow-in-{}", size.name())), ChevronDirection::UpDown, "More")
                        .size(size)
                        .narrow(),
                )
                .child(Button::new(id(format_args!("narrow-t-{}", size.name())), label).size(size))
                .child(Button::new(id(format_args!("narrow-tn-{}", size.name())), label).size(size).narrow())
        })));
        sections.push(
            Section::new("Loading")
                .children(Variant::ALL.map(|variant| {
                    Button::new(id(format_args!("loading-{}", variant.name())), "Save changes")
                        .variant(variant)
                        .loading(true)
                }))
                .child(Button::icon("loading-icon", Icon::RefreshCw, "Refresh").loading(true)),
        );
        sections.push(
            Section::new("States")
                .child(Button::new("state-disabled", "Disabled").disabled(true))
                .child(Button::new("state-disabled-solid", "Disabled").variant(Variant::Solid).disabled(true))
                .child(Button::new("state-link", "As a link").on_click(super::link::navigate("overview")))
                .child(
                    Stack::column().w(px(256.)).child(Button::new("state-spread", "Spread to the full width").spread()),
                )
                .child(Stack::column().w(px(256.)).child(
                    Button::new("state-centered", "Spread and centered").variant(Variant::Solid).spread_center(),
                )),
        );
        page(&INFO, sections, window, cx)
    }
}
