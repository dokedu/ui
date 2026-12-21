use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, Focusable as _, IntoElement, ParentElement as _, Render, Window};

use super::fields::{field, focus_on_open};
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "pin-input",
    title: "Pin input",
    group: Group::Forms,
    description: "One box per character for short codes. Pasting a code fills every box.",
    build: |window, cx| cx.new(|cx| PinInputPage::new(window, cx)).into(),
};

pub struct PinInputPage {
    code: Entity<PinInputState>,
    small_code: Entity<PinInputState>,
    short: Entity<PinInputState>,
    masked: Entity<PinInputState>,
    disabled: Entity<PinInputState>,
    verification: Entity<PinInputState>,
    expired: Entity<PinInputState>,
}

impl PinInputPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let pin = |length: usize, value: &'static str, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| PinInputState::new(length, window, cx).default_value(value))
        };
        let page = Self {
            code: pin(6, "", window, cx),
            small_code: pin(6, "", window, cx),
            short: pin(4, "", window, cx),
            masked: cx.new(|cx| PinInputState::new(4, window, cx).masked(true)),
            disabled: pin(6, "123", window, cx),
            verification: pin(6, "", window, cx),
            expired: pin(6, "481", window, cx),
        };
        focus_on_open(&page.code.focus_handle(cx), window, cx);
        page
    }
}

impl Render for PinInputPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("Sizes").column().child(
                Stack::column()
                    .gap(Space::S3)
                    .align(Align::Start)
                    .child(PinInput::new(&self.code))
                    .child(PinInput::new(&self.small_code).size(Size::Sm)),
            ),
            Section::new("Options").column().child(
                Stack::column()
                    .gap(Space::S3)
                    .align(Align::Start)
                    .child(PinInput::new(&self.short).input_type(PinInputType::Text).placeholder("·"))
                    .child(PinInput::new(&self.masked).placeholder("○"))
                    .child(PinInput::new(&self.disabled).disabled(true)),
            ),
            Section::new("In a field").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .align(Align::Start)
                    .child(field(
                        "Verification code",
                        Some("We sent it to your email"),
                        None,
                        PinInput::new(&self.verification),
                    ))
                    .child(field(
                        "Verification code",
                        None,
                        Some("This code has expired"),
                        PinInput::new(&self.expired).invalid(true),
                    )),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
