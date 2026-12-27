use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "checkbox",
    title: "Checkbox",
    group: Group::Forms,
    description: "Turns one option on or off, often inside a form.",
    build: |_, cx| cx.new(|_| CheckboxPage::default()).into(),
};

pub struct CheckboxPage {
    example: bool,
    notify: bool,
    unchecked: bool,
    slot_label: bool,
    terms: bool,
    email: bool,
    push: bool,
}

impl Default for CheckboxPage {
    fn default() -> Self {
        Self { example: true, unchecked: false, notify: true, slot_label: true, terms: false, email: true, push: false }
    }
}

impl Render for CheckboxPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let all = self.email && self.push;
        let some = !all && (self.email || self.push);
        let sections = vec![
            Section::example().child(
                Checkbox::new("example").label("Email me about new members").checked(self.example).on_change(
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.example = *checked;
                        cx.notify();
                    }),
                ),
            ),
            Section::new("States")
                .child(
                    Checkbox::new("state-unchecked")
                        .accessibility_label("Unchecked")
                        .checked(self.unchecked)
                        .on_change(cx.listener(|this, checked: &bool, _, cx| {
                            this.unchecked = *checked;
                            cx.notify();
                        })),
                )
                .child(Checkbox::new("state-checked").checked(true).accessibility_label("Checked"))
                .child(Checkbox::new("state-indeterminate").indeterminate(true).accessibility_label("Indeterminate"))
                .child(Checkbox::new("state-disabled").disabled(true).accessibility_label("Disabled"))
                .child(
                    Checkbox::new("state-disabled-checked")
                        .checked(true)
                        .disabled(true)
                        .accessibility_label("Disabled and checked"),
                ),
            Section::new("With a label").column().child(
                Stack::column()
                    .gap(Space::S2)
                    .align(Align::Start)
                    .child(
                        Checkbox::new("label-notify")
                            .label("Email me about new members")
                            .checked(self.notify)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.notify = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("label-slot")
                            .label_content(
                                Stack::row()
                                    .gap(Space::S1)
                                    .child(Text::new("Slot label with").color(Fg::Strong))
                                    .child(Text::new("formatting").color(Fg::Strong).weight(Weight::Medium)),
                            )
                            .accessibility_label("Slot label with formatting")
                            .checked(self.slot_label)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.slot_label = *checked;
                                cx.notify();
                            })),
                    )
                    .child(Checkbox::new("label-disabled").label("Disabled").disabled(true)),
            ),
            Section::new("Indeterminate parent").column().child(
                Stack::column()
                    .gap(Space::S2)
                    .align(Align::Start)
                    .child(
                        Checkbox::new("parent-all").label("All channels").checked(all).indeterminate(some).on_change(
                            cx.listener(|this, checked: &bool, _, cx| {
                                this.email = *checked;
                                this.push = *checked;
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        Stack::column()
                            .gap(Space::S2)
                            .align(Align::Start)
                            .child(Checkbox::new("parent-email").label("Email").checked(self.email).on_change(
                                cx.listener(|this, checked: &bool, _, cx| {
                                    this.email = *checked;
                                    cx.notify();
                                }),
                            ))
                            .child(Checkbox::new("parent-push").label("Push").checked(self.push).on_change(
                                cx.listener(|this, checked: &bool, _, cx| {
                                    this.push = *checked;
                                    cx.notify();
                                }),
                            )),
                    ),
            ),
            Section::new("In a field").column().child(
                Stack::column().gap(Space::S4).w(px(288.)).child(
                    Field::new()
                        .description("Required to create the organization")
                        .error("Accept the terms to continue")
                        .control(
                            Checkbox::new("field-terms").label("I accept the terms").checked(self.terms).on_change(
                                cx.listener(|this, checked: &bool, _, cx| {
                                    this.terms = *checked;
                                    cx.notify();
                                }),
                            ),
                        ),
                ),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
