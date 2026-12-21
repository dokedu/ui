use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "button",
    title: "Button",
    group: Group::Actions,
    description: "Actions and links. Outline is the default; solid is for the one main action.",
    build: |_, cx| cx.new(|_| ButtonPage).into(),
};

pub struct ButtonPage;

fn id(parts: impl std::fmt::Display) -> SharedString {
    SharedString::from(parts.to_string())
}

impl Render for ButtonPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sections: Vec<Section> = Tone::ALL
            .map(|tone| {
                Section::new(match tone {
                    Tone::Neutral => "Tone: neutral",
                    Tone::Danger => "Tone: danger",
                    Tone::Success => "Tone: success",
                    Tone::Warning => "Tone: warning",
                    Tone::Info => "Tone: info",
                    Tone::Purple => "Tone: purple",
                })
                .children(Variant::ALL.map(|variant| {
                    Button::new(id(format_args!("{}-{}", tone.name(), variant.name())), variant.name())
                        .variant(variant)
                        .tone(tone)
                }))
            })
            .into_iter()
            .collect();

        sections.push(Section::new("Sizes").children(Size::ALL.map(|size| {
            Button::new(id(format_args!("size-{}", size.name())), format!("Size {}", size.name())).size(size)
        })));
        sections.push(
            Section::new("Icons")
                .description("Icon-only buttons are square and need an aria-label.")
                .child(Button::new("icons-new", "New").variant(Variant::Solid).leading(Icon::Plus))
                .child(Button::new("icons-options", "Options").trailing(ChevronDirection::Down))
                .children(Size::ALL.map(|size| {
                    Button::icon(id(format_args!("icons-gear-{}", size.name())), Icon::Settings, "Settings")
                        .variant(Variant::Ghost)
                        .size(size)
                })),
        );
        sections.push(
            Section::new("Leading and trailing")
                .description("Slots are a square box with even padding around it: icons sit centered, avatars fill it.")
                .column()
                .children(Size::ALL.map(|size| {
                    Stack::row()
                        .gap(Space::S2)
                        .child(
                            Button::new(id(format_args!("lt-new-{}", size.name())), "New")
                                .size(size)
                                .leading(Icon::Plus),
                        )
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
                })),
        );
        sections.push(
            Section::new("Narrow")
                .description("Same height, less horizontal room. Normal, then narrow, per size.")
                .column()
                .children(Size::ALL.map(|size| {
                    Stack::row()
                        .gap(Space::S2)
                        .child(
                            Button::icon(
                                id(format_args!("narrow-i-{}", size.name())),
                                ChevronDirection::UpDown,
                                "More",
                            )
                            .size(size),
                        )
                        .child(
                            Button::icon(
                                id(format_args!("narrow-in-{}", size.name())),
                                ChevronDirection::UpDown,
                                "More",
                            )
                            .size(size)
                            .narrow(),
                        )
                        .child(
                            Button::new(id(format_args!("narrow-t-{}", size.name())), format!("Size {}", size.name()))
                                .size(size),
                        )
                        .child(
                            Button::new(id(format_args!("narrow-tn-{}", size.name())), format!("Size {}", size.name()))
                                .size(size)
                                .narrow(),
                        )
                })),
        );
        sections.push(
            Section::new("Loading")
                .description("Keeps its width; the loader sits over the hidden content.")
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
                .child(Button::new("state-link", "As a link").href("https://dokedu.org"))
                .child(
                    Stack::column().w(px(256.)).child(Button::new("state-spread", "Spread to the full width").spread()),
                ),
        );
        page(&INFO, sections, window, cx)
    }
}
