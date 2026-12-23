use super::fields::field;
use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window, px};

pub const INFO: PageInfo = PageInfo {
    slug: "date-picker",
    title: "Date picker",
    description: "A date field with a calendar.",
    group: Group::DateTime,
    build: |_, cx| cx.new(DatePickerPage::new).into(),
};

struct DatePickerPage {
    date: Entity<DateState>,
    sizes: Entity<DateState>,
    small: Entity<DateState>,
    empty: Entity<DateState>,
    two_months: Entity<DateState>,
    bounded: Entity<DateState>,
    weekday: Entity<DateState>,
    german: Entity<DateState>,
    field_date: Entity<DateState>,
    error: Entity<DateState>,
    disabled: Entity<DateState>,
}

impl DatePickerPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let now = DateState::today();

        Self {
            date: cx.new(|_| DateState::date(Some(now))),
            sizes: cx.new(|_| DateState::date(Some(now))),
            small: cx.new(|_| DateState::date(Some(now))),
            empty: cx.new(|_| DateState::date(None)),
            two_months: cx.new(|_| DateState::date(Some(now)).two_months()),
            bounded: cx.new(|_| DateState::date(Some(now)).date_bounds(now, now + 14.days())),
            weekday: cx.new(|_| {
                DateState::date(None).unavailable(|date| matches!(date.weekday().to_sunday_zero_offset(), 0 | 6))
            }),
            german: cx.new(|_| DateState::date(Some(now)).german()),
            field_date: cx.new(|_| DateState::date(Some(now))),
            error: cx.new(|_| DateState::date(Some(now - 3.days()))),
            disabled: cx.new(|_| DateState::date(Some(now))),
        }
    }
}

impl Render for DatePickerPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example()
                .child(Stack::column().w(px(224.)).child(DateField::new("date-picker-date", &self.date).picker())),
            Section::new("Sizes").child(
                Stack::column()
                    .w(px(224.))
                    .gap(Space::S3)
                    .child(DateField::new("date-picker-sizes", &self.sizes).picker())
                    .child(DateField::new("date-picker-small", &self.small).picker().size(Size::Sm)),
            ),
            Section::new("Empty")
                .child(Stack::column().w(px(224.)).child(DateField::new("date-picker-empty", &self.empty).picker())),
            Section::new("Two months").child(
                Stack::column().w(px(224.)).child(DateField::new("date-picker-two-months", &self.two_months).picker()),
            ),
            Section::new("Min and max").child(
                Stack::column().w(px(224.)).child(DateField::new("date-picker-bounded", &self.bounded).picker()),
            ),
            Section::new("Unavailable dates").child(
                Stack::column().w(px(224.)).child(DateField::new("date-picker-weekday", &self.weekday).picker()),
            ),
            Section::new("Locale")
                .child(Stack::column().w(px(224.)).child(DateField::new("date-picker-german", &self.german).picker())),
            Section::new("In a field").child(
                Stack::column()
                    .w(px(224.))
                    .gap(Space::S4)
                    .child(field(
                        "Due date",
                        Some("When the task is due"),
                        None,
                        DateField::new("date-picker-field-date", &self.field_date).picker(),
                    ))
                    .child(field(
                        "Renewal",
                        None,
                        Some("The renewal date has passed"),
                        DateField::new("date-picker-error", &self.error).picker(),
                    ))
                    .child(field(
                        "Disabled",
                        None,
                        None,
                        DateField::new("date-picker-disabled", &self.disabled).picker().disabled(true),
                    )),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
