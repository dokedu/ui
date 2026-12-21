use super::fields::field;
use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window, px};

pub const INFO: PageInfo = PageInfo {
    slug: "date-field",
    title: "Date field",
    description: "Types a date segment by segment.",
    group: Group::DateTime,
    build: |_, cx| cx.new(DateFieldPage::new).into(),
};

struct DateFieldPage {
    date: Entity<DateState>,
    sizes: Entity<DateState>,
    small: Entity<DateState>,
    empty: Entity<DateState>,
    with_time: Entity<DateState>,
    german: Entity<DateState>,
    bounded: Entity<DateState>,
    weekday: Entity<DateState>,
    field_date: Entity<DateState>,
    error: Entity<DateState>,
    disabled: Entity<DateState>,
}

impl DateFieldPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let now = DateState::today();
        let at = |hour, minute, second| Time::new(hour, minute, second, 0).unwrap();
        Self {
            date: cx.new(|_| DateState::date(Some(now))),
            sizes: cx.new(|_| DateState::date(Some(now))),
            small: cx.new(|_| DateState::date(Some(now))),
            empty: cx.new(|_| DateState::date(None)),
            with_time: cx.new(|_| DateState::date_time(Some(now), Some(at(9, 30, 0))).hour_cycle_24()),
            german: cx.new(|_| DateState::date(Some(now)).german()),
            bounded: cx.new(|_| DateState::date(Some(now)).date_bounds(now, now + 14.days())),
            weekday: cx.new(|_| {
                DateState::date(Some(now)).unavailable(|date| matches!(date.weekday().to_sunday_zero_offset(), 0 | 6))
            }),
            field_date: cx.new(|_| DateState::date(Some(now))),
            error: cx.new(|_| DateState::date(Some(now - 3.days()))),
            disabled: cx.new(|_| DateState::date(Some(now))),
        }
    }
}

impl Render for DateFieldPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(Stack::column().w(px(224.)).child(DateField::new("date-field-date", &self.date))),
            Section::new("Sizes").child(
                Stack::column()
                    .w(px(224.))
                    .gap(Space::S3)
                    .child(DateField::new("date-field-sizes", &self.sizes))
                    .child(DateField::new("date-field-small", &self.small).size(Size::Sm)),
            ),
            Section::new("Empty")
                .child(Stack::column().w(px(224.)).child(DateField::new("date-field-empty", &self.empty))),
            Section::new("Date and time")
                .child(Stack::column().w(px(288.)).child(DateField::new("date-field-with-time", &self.with_time))),
            Section::new("Locale")
                .child(Stack::column().w(px(224.)).child(DateField::new("date-field-german", &self.german))),
            Section::new("Min and max")
                .child(Stack::column().w(px(224.)).child(DateField::new("date-field-bounded", &self.bounded))),
            Section::new("Unavailable dates")
                .child(Stack::column().w(px(224.)).child(DateField::new("date-field-weekday", &self.weekday))),
            Section::new("In a field").child(
                Stack::column()
                    .w(px(224.))
                    .gap(Space::S4)
                    .child(field(
                        "Start date",
                        Some("When the workspace opens"),
                        None,
                        DateField::new("date-field-field-date", &self.field_date),
                    ))
                    .child(field(
                        "End date",
                        None,
                        Some("The end date is before the start date"),
                        DateField::new("date-field-error", &self.error),
                    ))
                    .child(field(
                        "Disabled",
                        None,
                        None,
                        DateField::new("date-field-disabled", &self.disabled).disabled(true),
                    )),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
