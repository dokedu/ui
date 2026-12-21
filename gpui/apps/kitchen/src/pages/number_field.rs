use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, Focusable as _, IntoElement, ParentElement as _, Render, Window, px};

use super::fields::{field, focus_on_open};
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "number-field",
    title: "Number field",
    group: Group::Forms,
    description: "A number input with steppers.",
    build: |window, cx| cx.new(|cx| NumberFieldPage::new(window, cx)).into(),
};

pub struct NumberFieldPage {
    example: Entity<InputState>,
    seats: Entity<InputState>,
    small_seats: Entity<InputState>,
    price: Entity<InputState>,
    share: Entity<InputState>,
    empty: Entity<InputState>,
    field_seats: Entity<InputState>,
    members: Entity<InputState>,
    disabled: Entity<InputState>,
}

impl NumberFieldPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let number = |value: &'static str, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| InputState::new(window, cx).default_value(value))
        };
        let page = Self {
            example: number("5", window, cx),
            seats: number("5", window, cx),
            small_seats: number("5", window, cx),
            price: number("12.5", window, cx),
            share: number("0.25", window, cx),
            empty: cx.new(|cx| InputState::new(window, cx).placeholder("Empty")),
            field_seats: number("5", window, cx),
            members: number("2", window, cx),
            disabled: number("3", window, cx),
        };
        focus_on_open(&page.example.focus_handle(cx), window, cx);
        page
    }
}

impl Render for NumberFieldPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(NumberField::new(&self.example).min(1.).max(10.).label("Seats").w(px(160.))),
            Section::new("Sizes").column().child(
                Stack::column()
                    .gap(Space::S3)
                    .w(px(160.))
                    .child(NumberField::new(&self.seats).min(1.).max(10.).label("Seats"))
                    .child(NumberField::new(&self.small_seats).min(1.).max(10.).size(Size::Sm).label("Seats")),
            ),
            Section::new("Formatted").column().child(
                Stack::column()
                    .gap(Space::S3)
                    .w(px(160.))
                    .child(
                        NumberField::new(&self.price)
                            .step(0.5)
                            .min(0.)
                            .format(NumberFormat::currency("€").locale(NumberLocale::De))
                            .label("Price"),
                    )
                    .child(
                        NumberField::new(&self.share)
                            .step(0.05)
                            .min(0.)
                            .max(1.)
                            .format(NumberFormat::percent())
                            .label("Share"),
                    )
                    .child(NumberField::new(&self.empty).label("Empty")),
            ),
            Section::new("In a field").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(224.))
                    .child(field(
                        "Seats",
                        Some("Between 1 and 10"),
                        None,
                        NumberField::new(&self.field_seats).min(1.).max(10.).label("Seats"),
                    ))
                    .child(field(
                        "Members",
                        None,
                        Some("The team has more members than that"),
                        NumberField::new(&self.members).invalid(true).label("Members"),
                    ))
                    .child(field("Disabled", None, None, NumberField::new(&self.disabled).disabled(true))),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
